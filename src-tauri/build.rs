fn main() -> Result<(), Box<dyn std::error::Error>> {
    let commandes = tauri_build::AppManifest::new().commands(&[
        "etat",
        "ouvrir",
        "activer",
        "fermer",
        "naviguer",
        "historique",
        "recharger",
        "endormir",
        "zone",
        "interne",
        "video",
        "fenetre",
        "fond",
        "place",
        "reglages",
        "regler",
        "chercher",
        "mettre_a_jour",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commandes))?;
    Ok(())
}
