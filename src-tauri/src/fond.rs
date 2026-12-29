use crate::erreurs::{Erreur, Resultat};
use image::{ImageFormat, ImageReader};
use std::io::Cursor;
use std::path::{Path, PathBuf};

const LARGEUR: u32 = 960;

// [FND-01]
pub fn chemin() -> Option<PathBuf> {
    let dossier = std::env::var_os("APPDATA")?;
    Some(Path::new(&dossier).join("Microsoft/Windows/Themes/TranscodedWallpaper"))
}

// [FND-02]
pub fn reduire(fichier: &Path) -> Resultat<Vec<u8>> {
    let image = ImageReader::open(fichier)?
        .with_guessed_format()?
        .decode()
        .map_err(|_| Erreur::Fond)?;
    let mut sortie = Cursor::new(Vec::new());
    image
        .thumbnail(LARGEUR, LARGEUR)
        .into_rgb8()
        .write_to(&mut sortie, ImageFormat::Jpeg)
        .map_err(|_| Erreur::Fond)?;
    Ok(sortie.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduit_et_refuse() {
        let f = std::env::temp_dir().join(format!("rhomb-fond-{}", std::process::id()));
        image::RgbImage::new(1920, 1080)
            .save_with_format(&f, ImageFormat::Png)
            .unwrap();
        let petit = image::load_from_memory(&reduire(&f).unwrap()).unwrap();
        assert_eq!((petit.width(), petit.height()), (960, 540));
        std::fs::write(&f, b"pas une image").unwrap();
        assert!(reduire(&f).is_err());
        std::fs::remove_file(f).unwrap();
    }
}
