use crate::erreurs::Resultat;
use tauri::Window;

// [PRE-01]
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn copier(fenetre: &Window, texte: &str) -> Resultat<()> {
    use crate::erreurs::Erreur;
    use std::time::Duration;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::DataExchange::{
        EmptyClipboard, GetClipboardSequenceNumber, RegisterClipboardFormatW,
    };
    use windows::core::w;
    use zeroize::Zeroizing;

    let hwnd = HWND(fenetre.hwnd()?.0.cast());
    let mut octets = Zeroizing::new(Vec::new());
    for unite in texte.encode_utf16().chain([0]) {
        octets.extend_from_slice(&unite.to_ne_bytes());
    }
    let echec = |e: windows::core::Error| Erreur::Systeme(e.to_string());
    let presse = Presse::ouvrir(hwnd).map_err(echec)?;
    unsafe { EmptyClipboard() }.map_err(echec)?;
    for nom in [
        w!("ExcludeClipboardContentFromMonitorProcessing"),
        w!("CanIncludeInClipboardHistory"),
        w!("CanUploadToCloudClipboard"),
    ] {
        presse
            .poser(unsafe { RegisterClipboardFormatW(nom) }, &[0; 4])
            .map_err(echec)?;
    }
    presse.poser(13, &octets).map_err(echec)?;
    drop(presse);
    let numero = unsafe { GetClipboardSequenceNumber() };
    let adresse = hwnd.0 as usize;
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(30));
        if unsafe { GetClipboardSequenceNumber() } == numero
            && let Ok(_presse) = Presse::ouvrir(HWND(adresse as *mut _))
        {
            let _ = unsafe { EmptyClipboard() };
        }
    });
    Ok(())
}

// [PRE-02]
#[cfg(windows)]
struct Presse;

#[cfg(windows)]
#[allow(unsafe_code)]
impl Presse {
    fn ouvrir(hwnd: windows::Win32::Foundation::HWND) -> windows::core::Result<Self> {
        use windows::Win32::System::DataExchange::OpenClipboard;
        unsafe { OpenClipboard(Some(hwnd)) }.map(|()| Self)
    }

    fn poser(&self, format: u32, octets: &[u8]) -> windows::core::Result<()> {
        use windows::Win32::Foundation::{GlobalFree, HANDLE};
        use windows::Win32::System::DataExchange::SetClipboardData;
        use windows::Win32::System::Memory::{
            GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock,
        };
        unsafe {
            let bloc = GlobalAlloc(GMEM_MOVEABLE, octets.len())?;
            let cible = GlobalLock(bloc).cast::<u8>();
            if cible.is_null() {
                let _ = GlobalFree(Some(bloc));
                return Err(windows::core::Error::from_thread());
            }
            std::ptr::copy_nonoverlapping(octets.as_ptr(), cible, octets.len());
            let _ = GlobalUnlock(bloc);
            if let Err(e) = SetClipboardData(format, Some(HANDLE(bloc.0))) {
                let _ = GlobalFree(Some(bloc));
                return Err(e);
            }
        }
        Ok(())
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
impl Drop for Presse {
    fn drop(&mut self) {
        use windows::Win32::System::DataExchange::CloseClipboard;
        let _ = unsafe { CloseClipboard() };
    }
}

#[cfg(not(windows))]
pub fn copier(_fenetre: &Window, _texte: &str) -> Resultat<()> {
    Ok(())
}
