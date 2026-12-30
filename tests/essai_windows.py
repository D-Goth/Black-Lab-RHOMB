import base64
import ctypes
import faulthandler
import functools
import glob
import http.server
import io
import json
import os
import pathlib
import sqlite3
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request
import winreg
from ctypes import wintypes

import psutil
import pyautogui
from PIL import ImageGrab
from playwright.sync_api import sync_playwright

ICI = pathlib.Path(__file__).resolve().parent
SORTIE = pathlib.Path("essai")
SORTIE.mkdir(exist_ok=True)
EXE = pathlib.Path(os.environ["LOCALAPPDATA"]) / "Black-Lab RHOMB" / "rhomb.exe"
SITES = ["https://black-lab.fr", "https://github.com/D-Goth", "https://v2.tauri.app"]
u32 = ctypes.windll.user32
u32.SetProcessDPIAware()
resume, echecs = [], []
faulthandler.dump_traceback_later(1100, exit=True)


def noter(texte):
    print(texte, flush=True)
    resume.append(texte)


def verifier(condition, message):
    noter(f"- {'✅' if condition else '❌'} {message}")
    if not condition:
        echecs.append(message)


def attendre(condition, message, duree=40):
    fin, derniere = time.time() + duree, None
    while time.time() < fin:
        try:
            if valeur := condition():
                return valeur
        except Exception as e:
            derniere = e
        time.sleep(0.4)
    print("dernière erreur :", derniere, flush=True)
    verifier(False, message)
    return None


def capture(nom):
    time.sleep(1)
    image = ImageGrab.grab()
    image.save(SORTIE / f"{nom}.png")
    if os.environ.get("CAPTURES_DANS_LE_JOURNAL"):
        petit, tampon = image.convert("RGB"), io.BytesIO()
        petit.thumbnail((1100, 1100))
        petit.save(tampon, "JPEG", quality=55)
        texte = base64.b64encode(tampon.getvalue()).decode()
        print(f"::group::capture {nom}", flush=True)
        for i in range(0, len(texte), 4000):
            print(f"IMG {nom} {texte[i:i + 4000]}")
        print("::endgroup::", flush=True)


def diagnostic(pid):
    print("fenêtres :", [f for f in fenetres() if f[1] and f[2] > 50], flush=True)
    try:
        for p in famille(pid):
            print("processus :", p.pid, p.status(), p.cmdline()[:1], [a for a in p.cmdline() if "debug" in a or "user-data" in a], flush=True)
    except psutil.Error as e:
        print("processus terminé :", e, flush=True)
    print("ports :", [c.laddr.port for c in psutil.net_connections() if c.status == "LISTEN" and 9000 < c.laddr.port < 9999], flush=True)


def fenetres():
    trouvees = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def voir(h, _):
        if u32.IsWindowVisible(h):
            t = ctypes.create_unicode_buffer(300)
            u32.GetWindowTextW(h, t, 300)
            r = wintypes.RECT()
            u32.GetWindowRect(h, ctypes.byref(r))
            pid = wintypes.DWORD()
            u32.GetWindowThreadProcessId(h, ctypes.byref(pid))
            trouvees.append((h, t.value, r.right - r.left, r.bottom - r.top, pid.value))
        return True

    u32.EnumWindows(voir, 0)
    return trouvees


def famille(pid):
    p = psutil.Process(pid)
    return [p, *p.children(recursive=True)]


def memoire(pid):
    total = nombre = 0
    for p in famille(pid):
        try:
            total += p.memory_full_info().uss
            nombre += 1
        except psutil.Error:
            pass
    return round(total / 1048576), nombre


def arreter(pid):
    for p in reversed(famille(pid)):
        try:
            p.kill()
        except psutil.Error:
            pass
    time.sleep(2)


def adresses():
    with urllib.request.urlopen("http://127.0.0.1:9222/json", timeout=3) as r:
        return [c["url"] for c in json.load(r) if c["type"] in ("page", "webview")]


class Muet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


serveur = http.server.ThreadingHTTPServer(("127.0.0.1", 8931), functools.partial(Muet, directory=str(ICI / "pages")))
threading.Thread(target=serveur.serve_forever, daemon=True).start()
LOCAL = "http://127.0.0.1:8931"

class Relais(http.server.BaseHTTPRequestHandler):
    recues = []
    timeout = 2

    def log_message(self, *_):
        pass

    def do_GET(self):
        self.recues.append(self.path)
        corps = b"<title>Relais</title><h1>par le relais</h1>"
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(corps)))
        self.end_headers()
        self.wfile.write(corps)

    def do_CONNECT(self):
        self.recues.append(self.path)
        self.send_error(502)


def faux_chrome():
    dossier = pathlib.Path(os.environ["LOCALAPPDATA"]) / "Google/Chrome/User Data/Profile 9"
    dossier.mkdir(parents=True, exist_ok=True)
    lien = lambda nom, url: {"type": "url", "name": nom, "url": url}
    barre = [lien("Page deux", f"{LOCAL}/deux.html"), {"type": "folder", "name": "Musique", "children": [lien("Suno", "https://suno.com/")]}]
    racines = {"bookmark_bar": {"type": "folder", "name": "Barre de favoris", "children": barre}, "other": {"type": "folder", "name": "Autres", "children": []}}
    (dossier / "Bookmarks").write_text(json.dumps({"roots": racines, "version": 1}), encoding="utf-8")
    base = sqlite3.connect(dossier / "History")
    base.execute("CREATE TABLE urls(id INTEGER PRIMARY KEY,url LONGVARCHAR,title LONGVARCHAR,visit_count INTEGER,typed_count INTEGER,last_visit_time INTEGER,hidden INTEGER DEFAULT 0)")
    base.execute("INSERT INTO urls(url,title,visit_count,typed_count,last_visit_time) VALUES('https://exemple.fr/chrome','Venue de Chrome',4,1,?)", (int((time.time() - 86400 + 11644473600) * 1e6),))
    base.commit()
    base.close()


installeur = glob.glob("src-tauri/target/release/bundle/nsis/*-setup.exe")[0]
subprocess.run([installeur, "/S"], check=True, timeout=180)
noter(f"## R.H.O.M.B. sous Windows\n\nInstallateur : {os.path.getsize(installeur) / 1048576:.1f} Mo · programme : {EXE.stat().st_size / 1048576:.1f} Mo\n")

for ruche in (winreg.HKEY_LOCAL_MACHINE, winreg.HKEY_CURRENT_USER):
    with winreg.CreateKeyEx(ruche, r"Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments", 0, winreg.KEY_SET_VALUE | winreg.KEY_WOW64_64KEY) as cle:
        winreg.SetValueEx(cle, "rhomb.exe", 0, winreg.REG_SZ, "--remote-debugging-port=9222")
environnement = {**os.environ, "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS": "--remote-debugging-port=9222"}
faux_chrome()
app = subprocess.Popen([str(EXE), f"{LOCAL}/un.html", f"{LOCAL}/deux.html", f"{LOCAL}/video.html"], env=environnement)

with sync_playwright() as pw:
    pret = attendre(lambda: all(any(b in u for u in adresses()) for b in ("tauri.localhost", "un.html", "deux.html", "video.html")), "les quatre vues sont là")
    navigateur = pret and pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
    if not navigateur:
        capture("echec")
        print("code de sortie :", app.poll(), flush=True)
        diagnostic(app.pid)
        sys.exit(1)

    def pages():
        return [p for c in navigateur.contexts for p in c.pages]

    def trouver(bout):
        return attendre(lambda: next((p for p in pages() if bout in p.url), None), f"page {bout} introuvable")

    cadre = trouver("tauri.localhost")
    video = trouver("video.html")
    un = trouver("un.html")

    noter("### Onglets")
    attendre(lambda: cadre.locator(".onglet").count() == 3, "trois onglets dans la colonne")
    verifier(cadre.locator(".onglet").count() == 3, "trois onglets dans une seule fenêtre")
    grandes = [f for f in fenetres() if f[4] == app.pid and f[2] > 300]
    verifier(len(grandes) == 1, "une seule fenêtre Windows")
    capture("1-onglets")

    noter("### Isolation des pages")
    essai = "async()=>{try{await window.__TAURI_INTERNALS__.invoke('etat');return 'ouvert'}catch(e){return 'refus : '+e}}"
    reponse = un.evaluate(essai)
    verifier(reponse.startswith("refus"), f"une page ne peut pas commander l'application ({reponse[:80]})")
    un.evaluate("()=>{location.href='http://tauri.localhost/index.html'}")
    time.sleep(2)
    verifier(un.evaluate("location.href").endswith("un.html"), "une page ne peut pas ouvrir l'interface à sa place")

    noter("### Compatibilité des pages")
    trace = un.evaluate("()=>[Object.isFrozen(Object.prototype), '__TAURI__' in window, (()=>{'use strict';try{const o={};o.toString=()=>'x';return true}catch{return false}})()]")
    verifier(trace == [False, False, True], "les pages reçoivent un JavaScript intact")

    noter("### Boutons")
    un.evaluate("()=>{window.marque=1}")
    cadre.click("#onglets .onglet:nth-child(1) .va")
    time.sleep(1)
    cadre.click("#recharger")
    time.sleep(2)
    verifier(un.evaluate("window.marque") is None, "recharger")
    cadre.fill("#adresse", f"{LOCAL}/deux.html?suite")
    cadre.press("#adresse", "Enter")
    time.sleep(2)
    verifier("suite" in un.evaluate("location.href"), "la barre d'adresse change la page")
    cadre.click("#arriere")
    time.sleep(2)
    verifier(un.evaluate("location.href").endswith("un.html"), "page précédente")
    principale = grandes[0][0]
    cadre.click("#agrandir")
    time.sleep(1.5)
    verifier(bool(u32.IsZoomed(principale)), "agrandir")
    capture("0-agrandie")
    cadre.click("#agrandir")
    time.sleep(1)
    cadre.click("#reduire")
    time.sleep(1.5)
    verifier(bool(u32.IsIconic(principale)), "réduire")
    u32.ShowWindow(principale, 9)
    u32.SetWindowPos(principale, -1, 0, 0, 0, 0, 3)
    time.sleep(1)
    cadre.click("#onglets .onglet:nth-child(3) .va")
    time.sleep(1)

    noter("### Vidéo détachée")
    video.evaluate("()=>{const v=document.querySelector('video');v.muted=false;return v.play().catch(()=>{v.muted=true;return v.play()})}")
    etat = lambda: video.evaluate("()=>{const v=document.querySelector('video');return{pip:!!document.pictureInPictureElement,t:v.currentTime,pause:v.paused,muet:v.muted}}")
    cadre.click("#detacher")
    verifier(bool(attendre(lambda: etat()["pip"], "vidéo détachée par le bouton", 10)), "le bouton détache la vidéo")
    cadre.click("#onglets .onglet:nth-child(2) .va")
    time.sleep(2)
    t1 = etat()["t"]
    time.sleep(2)
    fin = etat()
    verifier(fin["pip"] and not fin["pause"] and fin["t"] > t1, "la lecture continue quand on change d'onglet")
    capture("2-video-detachee")
    noter("  Fenêtres : " + ", ".join(f"« {f[1]} » {f[2]}×{f[3]}" for f in fenetres() if f[2] > 100 and f[1]))
    cadre.click("#onglets .onglet:nth-child(3) .va")
    cadre.click("#detacher")
    time.sleep(1.5)
    verifier(not etat()["pip"], "le bouton ramène la vidéo dans son onglet")
    noter(f"  Son actif pendant l'essai : {'non' if etat()['muet'] else 'oui'}")
    video.evaluate("()=>{const v=document.querySelector('video');v.muted=false;v.play()}")
    cadre.click("#onglets .onglet:nth-child(1) .va")
    time.sleep(2.5)
    verifier(etat()["pip"], "elle se détache toute seule en changeant d'onglet")

    noter("### Verre fumé")
    cadre.click("#nouveau")
    time.sleep(1)
    verifier(cadre.evaluate("()=>!document.querySelector('#papier').hidden && document.querySelector('#papier').naturalWidth>0"), "le fond d'écran est lu et flouté")
    capture("3-nouvel-onglet")
    cadre.click("#vers-reglages")
    cadre.click("#themes button:nth-child(4)")
    capture("4-reglages-nacre")
    cadre.click("#themes button:nth-child(1)")
    time.sleep(1)
    fichier = pathlib.Path(os.environ["APPDATA"]) / "fr.black-lab.rhomb" / "reglages.json"
    verifier(json.loads(fichier.read_text(encoding="utf-8"))["nacre"] is False, "les réglages sont enregistrés")

    noter("### Import, historique et effacement")
    cadre.click("[data-categorie=import]")
    ligne = cadre.locator("#sources .ligne", has_text="Profile 9")
    attendre(lambda: ligne.count() == 1, "le profil de Chrome est trouvé", 10)
    ligne.locator("button").click()
    attendre(lambda: "ajouté" in ligne.inner_text(), "import terminé", 20)
    noter("  " + ligne.locator("small").inner_text())
    verifier(cadre.locator(".fav", has_text="Chrome").count() == 1, "les favoris de Chrome sont dans leur dossier")
    ligne.locator("button").click()
    verifier(bool(attendre(lambda: ligne.inner_text().find("· 0 favori") >= 0, "second import", 20)), "un second import n'ajoute pas de doublon")
    cadre.locator(".fav .va", has_text="Chrome").click()
    capture("12-import")
    cadre.click("[data-categorie=historique]")
    verifier(bool(attendre(lambda: cadre.locator(".visite", has_text="Venue de Chrome").count() == 1, "historique importé", 10)), "l'historique de Chrome est repris")
    verifier(cadre.locator(".visite", has_text="un.html").count() == 1, "les pages vues sont dans l'historique")
    capture("13-historique")
    cadre.fill("#cherche-visites", "chrome")
    time.sleep(1)
    verifier(cadre.locator(".visite").count() == 1, "la recherche dans l'historique")
    cadre.fill("#cherche-visites", "")
    cadre.click("[data-categorie=saisie]")
    cadre.click("[data-panneau=saisie] input[data-regle=mots_de_passe]")
    time.sleep(1)
    capture("14-saisie")
    un.evaluate("()=>{document.cookie='essai=1;max-age=9999'}")
    for panneau, quoi in (("saisie", "saisies"), ("confidentialite", "sites"), ("historique", "historique")):
        cadre.click(f"[data-categorie={panneau}]")
        cadre.evaluate("()=>{document.querySelector('#message').textContent=''}")
        bouton = cadre.locator(f"[data-effacer={quoi}]")
        bouton.click()
        bouton.click()
        attendre(lambda: cadre.locator("#message").text_content(), "réponse à l'effacement", 15)
        verifier("effacé" in cadre.locator("#message").text_content(), f"effacer : {quoi} ({cadre.locator('#message').text_content()})")
    verifier("essai" not in un.evaluate("document.cookie"), "les cookies des pages sont vraiment effacés")
    verifier(cadre.locator(".visite").count() == 0, "l'historique est vide")
u32.PostMessageW(principale, 0x10, 0, 0)
try:
    app.wait(20)
except subprocess.TimeoutExpired:
    verifier(False, "l'application se ferme")

noter("### Reprise et raccourcis")
SESSION = fichier.with_name("session.json")
app = subprocess.Popen([str(EXE)], env=environnement)
attendre(lambda: any("127.0.0.1:8931" in u for u in adresses()), "un onglet repris")
time.sleep(3)
with sync_playwright() as pw:
    navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
    cadre = next(p for c in navigateur.contexts for p in c.pages if "tauri.localhost" in p.url)
    verifier(cadre.locator(".onglet").count() == 3 and cadre.locator(".onglet.veille").count() == 2, "trois onglets repris, un seul chargé")
    cadre.click("#onglets .onglet:nth-child(1) .va")
    time.sleep(2)
    h = next(f[0] for f in fenetres() if f[4] == app.pid and f[2] > 300)
    r = wintypes.RECT()
    u32.GetWindowRect(h, ctypes.byref(r))

    def touches(*combinaison):
        u32.SetForegroundWindow(h)
        pyautogui.hotkey(*combinaison, interval=0.08)
        time.sleep(1.5)

    def nombre():
        return cadre.locator(".onglet").count()

    def rang():
        return cadre.evaluate("()=>[...document.querySelectorAll('.onglet')].findIndex(o=>o.classList.contains('actif'))+1")

    u32.SetWindowPos(h, -1, 0, 0, 0, 0, 3)
    pyautogui.click(r.right - 120, r.bottom - 120)
    time.sleep(0.5)
    touches("ctrl", "tab")
    verifier(rang() == 2, "Ctrl+Tab depuis une page")
    touches("ctrl", "3")
    verifier(rang() == 3, "Ctrl+3")
    touches("ctrl", "w")
    verifier(nombre() == 2, "Ctrl+W")
    touches("ctrl", "shift", "t")
    verifier(nombre() == 3, "Ctrl+Maj+T rouvre l'onglet fermé")
    vue = next(p for c in navigateur.contexts for p in c.pages if p.url == cadre.input_value("#adresse"))
    place = lambda: cadre.evaluate("()=>document.querySelector('main').getBoundingClientRect().width")
    avant = place()
    touches("ctrl", "b")
    verifier(cadre.locator("aside").is_hidden() and place() > avant + 200, "Ctrl+B cache la colonne")
    verifier(abs(vue.evaluate("innerWidth") - place()) < 25, "la page prend la place libérée")
    capture("15-sans-colonne")
    touches("ctrl", "b")
    verifier(cadre.locator("aside").is_visible(), "Ctrl+B la ramène")
    echelle = cadre.evaluate("devicePixelRatio")
    bord = cadre.locator("#poignee").bounding_box()
    marge = (r.right - r.left - cadre.evaluate("innerWidth") * echelle) / 2
    x, y = r.left + int(marge + (bord["x"] + 4) * echelle), r.top + int((bord["y"] + 200) * echelle)
    pyautogui.moveTo(x, y)
    pyautogui.mouseDown()
    pyautogui.moveTo(x + int(110 * echelle), y, duration=0.6)
    pyautogui.mouseUp()
    time.sleep(1.5)
    largeur = cadre.evaluate("()=>document.querySelector('aside').offsetWidth")
    verifier(abs(largeur - 374) < 14, f"la colonne s'élargit à la souris, même au-dessus de la page ({largeur} px)")
    verifier(abs(vue.evaluate("innerWidth") - place()) < 25, "la page suit")
    capture("16-colonne-large")
    pyautogui.click(r.right - 120, r.bottom - 120)
    favoris = cadre.locator(".fav").count()
    dossier = cadre.locator(".fav", has_text="Chrome").first
    dossier.locator(".va").click()
    essaim = cadre.locator(".fav", has_text="Barre de favoris")
    if essaim.count():
        dossier = essaim.first
    dossier.hover()
    dossier.locator("[aria-label^=Ouvrir]").click()
    capture("20-dossier")
    cadre.click(".poser button:has-text('Ajouter')")
    time.sleep(2)
    verifier(nombre() == 3 and rang() == 2, "ouvrir un dossier : une page déjà ouverte n'est pas doublée")
    dossier.hover()
    dossier.locator("[aria-label^=Ouvrir]").click()
    cadre.click(".poser button:has-text('Remplacer')")
    time.sleep(2)
    verifier(nombre() == 1 and "deux.html" in cadre.input_value("#adresse"), "remplacer : seuls les liens du dossier restent")
    verifier(sum("127.0.0.1:8931" in u for u in adresses()) == 1, "remplacer : les anciennes pages sont vraiment fermées")
    pyautogui.click(r.right - 120, r.bottom - 120)
    touches("ctrl", "shift", "t")
    touches("ctrl", "shift", "t")
    verifier(nombre() == 3, "Ctrl+Maj+T ramène les onglets remplacés")
    cadre.locator(".fav .va", has_text="Chrome").first.click()
    cadre.locator(".onglet .va", has_text="Page un").first.click()
    time.sleep(1)
    pyautogui.click(r.right - 120, r.bottom - 120)
    touches("ctrl", "d")
    verifier(cadre.locator(".fav").count() == favoris + 1 and "actif" in cadre.locator("#marquer").get_attribute("class"), "Ctrl+D ajoute la page aux favoris")
    touches("ctrl", "l")
    verifier(cadre.evaluate("document.activeElement.id") == "adresse", "Ctrl+L")
    touches("ctrl", "t")
    verifier(cadre.locator("#accueil").is_visible() and cadre.evaluate("document.activeElement.id") == "question", "Ctrl+T")
    capture("11-raccourcis")
    cadre.click("#onglets .onglet:nth-child(1) .va")
    time.sleep(1.5)
    pyautogui.click(r.right - 120, r.bottom - 120)
    touches("ctrl", "h")
    verifier(cadre.locator("[data-panneau=historique]").is_visible(), "Ctrl+H ouvre l'historique")
arreter(app.pid)
verifier(len(json.loads(SESSION.read_text(encoding="utf-8"))["onglets"]) == 3, "les onglets sont gardés même après un arrêt brutal")
SESSION.unlink()

noter("### Coffre")
PRINCIPAL = "essai de phrase principale"
app = subprocess.Popen([str(EXE), f"{LOCAL}/connexion.html"], env=environnement)
attendre(lambda: any("connexion.html" in u for u in adresses()), "page de connexion")
time.sleep(3)


def choix_ouvert(cadre):
    return cadre.locator("#trousseau .choix button", has_text="moi@essai.fr").count() == 1


def presse_papiers():
    return subprocess.run(["powershell", "-NoProfile", "-Command", "Get-Clipboard"], capture_output=True, text=True, timeout=30).stdout.strip()


with sync_playwright() as pw:
    navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
    vues = [p for c in navigateur.contexts for p in c.pages]
    cadre = next(p for p in vues if "tauri.localhost" in p.url)
    page = next(p for p in vues if "connexion.html" in p.url)
    cadre.click("#vers-reglages")
    cadre.click("[data-categorie=saisie]")
    cadre.fill("#mot-1", PRINCIPAL)
    cadre.fill("#mot-2", PRINCIPAL)
    cadre.click("#creer-coffre [type=submit]")
    verifier(bool(attendre(lambda: cadre.locator("#dedans").is_visible(), "coffre créé", 20)), "le coffre se crée")
    verifier(cadre.locator("#choisir-csv").is_disabled(), "pas d'import sans accepter la responsabilité")
    cadre.click("#accepter")
    export = pathlib.Path(tempfile.mkdtemp()) / "mots.csv"
    export.write_text(f'name,url,username,password,note\nEssai,{LOCAL}/connexion.html,moi@essai.fr,"s3cret,""é",\nAutre,https://autre.fr/,x,y,\n', encoding="utf-8")
    cadre.set_input_files("#fichier-csv", str(export))
    attendre(lambda: "ajouté" in cadre.locator("#bilan-csv").inner_text(), "import du CSV", 15)
    noter("  " + cadre.locator("#bilan-csv").inner_text())
    capture("21-coffre")
    bulles = [f for f in fenetres() if f[4] in {p.pid for p in famille(app.pid)} and 250 < f[2] < 450 and 180 < f[3] < 420]
    verifier(not bulles, f"le moteur ne propose pas d'enregistrer le mot de passe principal {bulles or ''}")
    brut = fichier.with_name("coffre.json").read_text(encoding="utf-8")
    verifier(not any(t in brut for t in ("s3cret", "essai.fr", "autre.fr")), "rien n'est lisible dans le fichier du coffre")
    cadre.locator(".compte", has_text="moi@essai.fr").locator("[title^=Copier]").click()
    time.sleep(1.5)
    verifier(presse_papiers() == 's3cret,"é', "copie du mot de passe")
    cadre.click("#onglets .onglet:nth-child(1) .va")
    time.sleep(1)
    cadre.click("#remplir")
    choix = cadre.locator("#trousseau .choix button")
    attendre(lambda: choix.count() == 1, "un seul compte proposé", 10)
    verifier(choix.count() == 1, "seul le compte de ce site est proposé")
    capture("22-remplir")
    verifier(page.evaluate("document.querySelector('#mot').value") == "", "rien n'est rempli avant le clic")
    choix.click()
    time.sleep(1.5)
    champs = page.evaluate("()=>Object.fromEntries([...document.querySelectorAll('input')].map(e=>[e.id,e.value]))")
    verifier(champs == {"recherche": "", "neuf": "", "cache": "", "qui": "moi@essai.fr", "mot": 's3cret,"é'}, "la page est remplie, et seulement les bons champs")
    time.sleep(28)
    verifier(presse_papiers() == "", "le presse-papiers est vidé après 30 secondes")
u32.PostMessageW(next(f[0] for f in fenetres() if f[4] == app.pid and f[2] > 300), 0x10, 0, 0)
app.wait(20)
app = subprocess.Popen([str(EXE), f"{LOCAL}/connexion.html"], env=environnement)
attendre(lambda: any("connexion.html" in u for u in adresses()), "relance")
time.sleep(3)
with sync_playwright() as pw:
    navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
    cadre = next(p for c in navigateur.contexts for p in c.pages if "tauri.localhost" in p.url)
    cadre.click("#onglets .onglet:last-child .va")
    cadre.click("#remplir")
    verrou = cadre.locator("#trousseau input")
    attendre(lambda: verrou.count() == 1, "coffre verrouillé", 10)
    verrou.fill("mauvaise phrase")
    verrou.press("Enter")
    attendre(lambda: "incorrect" in cadre.locator("#trousseau p").inner_text(), "refus", 10)
    verifier("incorrect" in cadre.locator("#trousseau p").inner_text(), "verrouillé au démarrage, un mauvais mot de passe est refusé")
    verrou.fill(PRINCIPAL)
    verrou.press("Enter")
    verifier(bool(attendre(lambda: choix_ouvert(cadre), "déverrouillage", 15)), "le bon mot de passe l'ouvre")
    while cadre.locator(".onglet").count():
        cadre.evaluate("()=>document.querySelector('.onglet .clore').click()")
        time.sleep(0.8)
    cadre.click("#vers-reglages")
    cadre.click("[data-categorie=confidentialite]")
    bouton = cadre.locator("[data-effacer=sites]")
    bouton.click()
    bouton.click()
    attendre(lambda: cadre.locator("#message").text_content(), "réponse sans onglet", 15)
    verifier("C'est effacé" in cadre.locator("#message").text_content(), "effacer marche aussi sans aucun onglet")
arreter(app.pid)
SESSION.unlink(missing_ok=True)

noter("### Dialogues")
app = subprocess.Popen([str(EXE), f"{LOCAL}/dialogue.html"], env=environnement)


def titres():
    with urllib.request.urlopen("http://127.0.0.1:9222/json", timeout=3) as r:
        return [c["title"] for c in json.load(r)]


attendre(lambda: any("dialogue.html" in u for u in adresses()), "page avec dialogue")
time.sleep(5)
capture("23-dialogue")
verifier(not any("Dialogue" in t for t in titres()), "la page attend une réponse")
u32.SetForegroundWindow(next(f[0] for f in fenetres() if f[4] == app.pid and f[2] > 300))
pyautogui.press("enter")
verifier(bool(attendre(lambda: "Dialogue true" in titres(), "réponse au dialogue", 10)), "les dialogues des pages s'affichent et répondent")
arreter(app.pid)
SESSION.unlink(missing_ok=True)

noter("### Enregistrement dans le coffre")
app = subprocess.Popen([str(EXE), f"{LOCAL}/entree.html"], env=environnement)
attendre(lambda: any("entree.html" in u for u in adresses()), "formulaire")
time.sleep(3)
with sync_playwright() as pw:
    navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
    vues = [p for c in navigateur.contexts for p in c.pages]
    cadre = next(p for p in vues if "tauri.localhost" in p.url)
    page = next(p for p in vues if "entree.html" in p.url)
    page.fill("#qui", "neuf@essai.fr")
    page.fill("#mot", "nouveau-secret")
    page.click("#aller")
    offre = cadre.locator("#proposition")
    verifier(bool(attendre(lambda: offre.is_visible(), "proposition", 15)), "après une connexion, le coffre propose de l'enregistrer")
    verifier("nouveau-secret" not in cadre.content(), "l'interface ne reçoit pas le mot de passe")
    capture("24-proposition")
    offre.locator("input[type=password]").fill(PRINCIPAL)
    offre.locator(".fort").click()
    attendre(lambda: offre.is_hidden(), "enregistrement", 20)
    cadre.click("#vers-reglages")
    cadre.click("[data-categorie=saisie]")
    verifier(bool(attendre(lambda: cadre.locator(".compte", has_text="neuf@essai.fr").count() == 1, "compte enregistré", 10)), "le compte est dans le coffre")
    verifier(page.evaluate("[typeof rhombe, typeof masquer].join()") == "undefined,undefined", "la page ne voit pas le pont")
    cadre.click("#onglets .onglet:nth-child(1) .va")
    page.goto(f"{LOCAL}/entree.html")
    page.fill("#qui", "neuf@essai.fr")
    page.fill("#mot", "nouveau-secret")
    page.click("#aller")
    time.sleep(3)
    verifier(offre.is_hidden(), "un compte déjà connu n'est pas proposé de nouveau")
arreter(app.pid)
SESSION.unlink(missing_ok=True)

noter("### Publicités et cookies")
LISTES = fichier.with_name("listes")
verifier(bool(attendre(lambda: len(list(LISTES.glob("*.txt"))) == 8, "listes", 60)), "les huit listes sont téléchargées")
app = subprocess.Popen([str(EXE), "http://essai.localhost:8931/pubs.html"], env=environnement)
attendre(lambda: any("pubs.html" in u for u in adresses()), "page avec pubs")
time.sleep(8)
VOIR = "()=>({...essais, pub_visible:document.querySelector('#pub').getClientRects().length>0, bandeau:!!document.querySelector('#onetrust-banner-sdk'), cookie:document.cookie})"
with sync_playwright() as pw:
    navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
    vues = [p for c in navigateur.contexts for p in c.pages]
    cadre = next(p for p in vues if "tauri.localhost" in p.url)
    page = next(p for p in vues if "pubs.html" in p.url)
    vu = page.evaluate(VOIR)
    noter(f"  {vu}")
    verifier(vu["pub"] == "200 application/javascript", "le script de pub est remplacé par un leurre")
    verifier(vu["image"] == "refus", "l'image de pub est bloquée")
    verifier(vu["saine"] == "opaque", "une adresse ordinaire passe")
    verifier(not vu["pub_visible"], "l'emplacement publicitaire est masqué")
    verifier(not vu["bandeau"] and "refuse" in vu["cookie"], "le bandeau de cookies est refusé")
    cadre.click("#bouclier")
    time.sleep(1)
    noter("  " + cadre.locator("#etude").inner_text().replace("\n", " "))
    capture("25-bouclier")
    page.evaluate("document.cookie='choix=;max-age=0'")
    cadre.click("#etude button")
    time.sleep(6)
    vu = page.evaluate(VOIR)
    noter(f"  Coupé : {vu}")
    verifier(vu["pub_visible"] and vu["bandeau"] and vu["pub"] != "200 application/javascript", "« Couper sur ce site » rend la page telle quelle")
arreter(app.pid)
regles = json.loads(fichier.read_text(encoding="utf-8"))
fichier.write_text(json.dumps({**regles, "exemptes": []}), encoding="utf-8")
SESSION.unlink(missing_ok=True)

noter("### Proxy et redémarrage")
relais = http.server.ThreadingHTTPServer(("127.0.0.1", 8932), Relais)
threading.Thread(target=relais.serve_forever, daemon=True).start()
app = subprocess.Popen([str(EXE), "http://example.com/"], env=environnement)
attendre(lambda: any("example.com" in u for u in adresses()), "une page ouverte sans proxy")
time.sleep(3)
verifier(not Relais.recues, "sans proxy, rien ne passe par le relais")
rhombs = lambda: {p.pid for p in psutil.process_iter(["name"]) if p.info["name"] == "rhomb.exe"}
with sync_playwright() as pw:
    navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
    cadre = next(p for c in navigateur.contexts for p in c.pages if "tauri.localhost" in p.url)
    verifier(cadre.evaluate("()=>document.querySelector('aside').offsetWidth") > 340, "la largeur de la colonne est gardée")
    cadre.click("#vers-reglages")
    cadre.click("[data-categorie=reseau]")
    cadre.fill("#proxy", "nimporte quoi")
    cadre.click("#former-proxy [type=submit]")
    time.sleep(1)
    noter("  Refus : " + cadre.locator("#etat-proxy").inner_text())
    verifier("Enregistré" not in cadre.locator("#etat-proxy").inner_text(), "une adresse invalide est refusée")
    cadre.fill("#proxy", "http://127.0.0.1:8932")
    cadre.click("#former-proxy [type=submit]")
    time.sleep(1)
    verifier("Redémarrez" in cadre.locator("#etat-proxy").inner_text(), "le proxy attend un redémarrage")
    capture("17-proxy")
    anciens = rhombs()
    try:
        cadre.click("#redemarrer", timeout=5000)
    except Exception as e:
        print("coupure :", type(e).__name__, flush=True)
attendre(lambda: rhombs() and not rhombs() & anciens, "R.H.O.M.B. redémarre")
attendre(lambda: any("example.com" in u for u in adresses()), "l'onglet revient après le redémarrage")
time.sleep(4)
def releve():
    for p in psutil.process_iter(["name", "pid", "ppid", "create_time"]):
        try:
            if p.info["name"] == "rhomb.exe" or (p.info["name"] == "msedgewebview2.exe" and not any(a.startswith("--type=") for a in p.cmdline())):
                print("  ", p.info, [a for a in p.cmdline() if "proxy" in a or "://" in a], flush=True)
        except psutil.Error:
            pass
    print("   réglages :", json.loads(fichier.read_text(encoding="utf-8"))["proxy"], "· moteur :", fichier.with_name("moteur.json").read_text(encoding="utf-8")[:300], flush=True)
    print("   relais :", Relais.recues[:10], "· adresses :", adresses(), flush=True)


with sync_playwright() as pw:
    navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
    next(p for c in navigateur.contexts for p in c.pages if "example.com" in p.url).goto("http://example.com/neuve", timeout=15000)
if "http://example.com/neuve" not in Relais.recues:
    releve()
verifier("http://example.com/neuve" in Relais.recues, "après le redémarrage, la page passe par le relais")
capture("18-relais")
relais.shutdown()
relais.server_close()
time.sleep(4)
with sync_playwright() as pw:
    navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
    vues = [p for c in navigateur.contexts for p in c.pages]
    page = next(p for p in vues if "example.com" in p.url)
    try:
        reponse = page.goto("http://example.com/direct", timeout=15000)
        print("   réponse :", reponse.status, reponse.server_addr(), flush=True)
        verifier(False, "relais coupé, la page ne passe pas en direct")
    except Exception as e:
        verifier("ERR_PROXY" in str(e), f"relais coupé, la page ne passe pas en direct ({str(e).splitlines()[0][-60:]})")
for pid in rhombs():
    arreter(pid)
regles = json.loads(fichier.read_text(encoding="utf-8"))


def proxy_du_moteur(pid):
    lignes = []
    for p in famille(pid):
        try:
            if p.name() == "msedgewebview2.exe":
                lignes.append(p.cmdline())
        except psutil.Error:
            pass
    principales = [ligne for ligne in lignes if not any(a.startswith("--type=") for a in ligne)]
    return any("--proxy-server" in a for a in principales[0]) if principales else None


def demarrer(proxy):
    fichier.write_text(json.dumps({**regles, "proxy": proxy}), encoding="utf-8")
    return subprocess.Popen([str(EXE), f"{LOCAL}/un.html"], env=environnement)


bons = 0
for tour in range(6):
    voulu = tour % 2 == 0
    app = demarrer("http://127.0.0.1:8932" if voulu else "")
    attendre(lambda: next((f for f in fenetres() if f[4] == app.pid and f[2] > 300), None) and proxy_du_moteur(app.pid) is not None, "relance rapide")
    bons += proxy_du_moteur(app.pid) is voulu
    time.sleep(3)
    u32.PostMessageW(next(f[0] for f in fenetres() if f[4] == app.pid and f[2] > 300), 0x10, 0, 0)
    app.wait(20)
verifier(bons == 6, f"fermé puis rouvert aussitôt, le proxy suit toujours les réglages ({bons}/6)")
relais = http.server.ThreadingHTTPServer(("127.0.0.1", 8932), Relais)
threading.Thread(target=relais.serve_forever, daemon=True).start()
SESSION.unlink(missing_ok=True)
fichier.write_text(json.dumps({**regles, "proxy": ""}), encoding="utf-8")
app = subprocess.Popen([str(EXE), "http://example.com/?tour"], env=environnement)
bons = 0
for tour in range(8):
    voulu = tour % 2 == 0
    pid = next(iter(rhombs()))
    attendre(lambda: proxy_du_moteur(pid) is not None and any("example.com" in u for u in adresses()), "moteur prêt")
    time.sleep(2)
    with sync_playwright() as pw:
        navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
        cadre = next(p for c in navigateur.contexts for p in c.pages if "tauri.localhost" in p.url)
        cadre.click("#vers-reglages")
        cadre.click("[data-categorie=reseau]")
        cadre.fill("#proxy", "http://127.0.0.1:8932" if voulu else "")
        cadre.click("#former-proxy [type=submit]")
        time.sleep(0.5)
        Relais.recues.clear()
        try:
            cadre.click("#redemarrer", timeout=5000)
        except Exception as e:
            print("coupure :", type(e).__name__, flush=True)
    attendre(lambda: rhombs() and pid not in rhombs(), "redémarrage")
    pid = next(iter(rhombs()))
    attendre(lambda: proxy_du_moteur(pid) is not None, "nouveau moteur")
    time.sleep(5)
    adresse_vue = f"http://example.com/tour{tour}"
    with sync_playwright() as pw:
        navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
        page = next(p for c in navigateur.contexts for p in c.pages if "example.com" in p.url)
        page.goto(adresse_vue, timeout=15000)
    juste = proxy_du_moteur(pid) is voulu and (adresse_vue in Relais.recues) is voulu
    bons += juste
    if not juste:
        print("tour", tour, "voulu", voulu, flush=True)
        releve()
verifier(bons == 8, f"huit redémarrages par le bouton, le proxy suit à chaque fois ({bons}/8)")
for pid in rhombs():
    arreter(pid)
relais.shutdown()
relais.server_close()
SESSION.unlink(missing_ok=True)
app = demarrer("")
attendre(lambda: any("un.html" in u for u in adresses()), "première fenêtre")
time.sleep(3)
seconde = demarrer("http://127.0.0.1:8932")
time.sleep(20)
verifier(proxy_du_moteur(seconde.pid) is None and any(f[4] == seconde.pid and f[1] == "R.H.O.M.B." for f in fenetres()), "une seconde fenêtre refuse de naviguer sans le proxy demandé")
capture("19-refus")
arreter(seconde.pid)
arreter(app.pid)
fichier.write_text(json.dumps({**regles, "proxy": ""}), encoding="utf-8")
SESSION.unlink(missing_ok=True)

noter("### Mémoire (trois mêmes sites, 25 s après l'ouverture)\n")
mesures = {}
app = subprocess.Popen([str(EXE), *SITES], env=environnement)
time.sleep(25)
mesures["R.H.O.M.B."] = memoire(app.pid)
capture("5-sites")
with sync_playwright() as pw:
    navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
    cadre = next(p for c in navigateur.contexts for p in c.pages if "tauri.localhost" in p.url)
    for rang in (1, 2):
        cadre.evaluate(f"()=>document.querySelector('#onglets .onglet:nth-child({rang}) .dodo').click()")
    time.sleep(8)
    verifier(cadre.locator(".onglet.veille").count() == 2, "deux onglets mis en veille")
    mesures["R.H.O.M.B., deux onglets en veille"] = memoire(app.pid)
    cadre.click("#onglets .onglet:nth-child(1) .va")
    verifier(bool(attendre(lambda: any("black-lab.fr" in u for u in adresses()), "réveil d'un onglet", 15)), "un onglet en veille se rouvre au clic")
arreter(app.pid)
SESSION.unlink(missing_ok=True)

noter("### YouTube")
app = subprocess.Popen([str(EXE), "https://www.youtube.com/results?search_query=warframe", "https://nav.smartscreen.msft.net/phishingdemo.html", "https://www.youtube.com/watch?v=jNQXAC9IVRw"], env=environnement)
attendre(lambda: sum("youtube.com" in u for u in adresses()) >= 2, "YouTube s'ouvre")
time.sleep(12)
with sync_playwright() as pw:
    navigateur = pw.chromium.connect_over_cdp("http://127.0.0.1:9222")
    vues = [p for c in navigateur.contexts for p in c.pages]
    cadre = next(p for p in vues if "tauri.localhost" in p.url)
    liste = next(p for p in vues if "results" in p.url)
    verifier(bool(attendre(lambda: liste.locator("ytd-video-renderer").count() > 3, "liste de vidéos", 30)), "YouTube affiche les vidéos")
    film = next(p for p in vues if "watch" in p.url)
    film.evaluate("()=>{document.querySelector('video')?.play().catch(()=>0)}")
    time.sleep(6)
    noter("  Lecture : " + str(film.evaluate("()=>{const v=document.querySelector('video');return v?`${v.currentTime.toFixed(1)} s, état ${v.readyState}`:'pas de lecteur'}")) + " · " + film.title()[:80])
    noter("  Annonces dans la réponse de YouTube : " + str(film.evaluate("()=>{const r=window.ytInitialPlayerResponse||{};return ['adPlacements','adSlots','playerAds'].filter(k=>r[k]!==undefined).join()||'aucune'}")))
    verifier(film.evaluate("()=>{const r=JSON.parse('{\"playerResponse\":{\"adPlacements\":[1]},\"adPlacements\":[1],\"adSlots\":[1],\"b\":1}');return !!window.ytInitialPlayerResponse && window.ytInitialPlayerResponse.adPlacements===undefined}"), "YouTube ne reçoit pas de publicités à placer")
    capture("7-youtube")
    cadre.click("#onglets .onglet:nth-child(1) .va")
    capture("8-youtube-liste")
    cadre.click("#onglets .onglet:nth-child(2) .va")
    capture("9-smartscreen")
    interrupteur = cadre.locator("aside input[data-regle=smartscreen]")
    verifier(interrupteur.is_checked(), "SmartScreen est actif au départ")
    interrupteur.click()
    time.sleep(1.5)
    fichier = pathlib.Path(os.environ["APPDATA"]) / "fr.black-lab.rhomb" / "reglages.json"
    verifier(json.loads(fichier.read_text(encoding="utf-8"))["smartscreen"] is False and cadre.locator("#message").is_hidden(), "l'interrupteur le coupe")
    cadre.click("#recharger")
    time.sleep(4)
    capture("10-smartscreen-coupe")
    interrupteur.click()
    time.sleep(1)
arreter(app.pid)

edge = next(p for p in (pathlib.Path(os.environ[v]) / "Microsoft/Edge/Application/msedge.exe" for v in ("ProgramFiles(x86)", "ProgramFiles")) if p.exists())
profil = tempfile.mkdtemp()
app = subprocess.Popen([str(edge), f"--user-data-dir={profil}", "--no-first-run", "--no-default-browser-check", *SITES])
time.sleep(25)
mesures["Edge, profil neuf"] = memoire(app.pid)
capture("6-edge")
arreter(app.pid)
noter("| Navigateur | Mémoire privée | Processus |\n| --- | --- | --- |")
for nom, (mo, n) in mesures.items():
    noter(f"| {nom} | {mo} Mo | {n} |")

if chemin := os.environ.get("GITHUB_STEP_SUMMARY"):
    pathlib.Path(chemin).write_text("\n".join(resume), encoding="utf-8")
(SORTIE / "resume.md").write_text("\n".join(resume), encoding="utf-8")
sys.exit(1 if echecs else 0)
