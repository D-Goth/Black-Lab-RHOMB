use tauri::Webview;

// [CLA-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum Action {
    Nouveau,
    Fermer,
    Rouvrir,
    Adresse,
    Colonne,
    Favori,
    Historique,
    Voisin(isize),
    Rang(usize),
}

// [CLA-02]
#[cfg(any(windows, test))]
fn action(touche: u32, ctrl: bool, maj: bool, alt: bool) -> Option<Action> {
    const TAB: u32 = 0x09;
    const F6: u32 = 0x75;
    match (touche, ctrl, maj, alt) {
        (0x54, true, false, false) => Some(Action::Nouveau),
        (0x54, true, true, false) => Some(Action::Rouvrir),
        (0x57, true, false, false) => Some(Action::Fermer),
        (0x4C, true, false, false) | (0x44, false, false, true) | (F6, false, false, false) => {
            Some(Action::Adresse)
        }
        (0x42, true, false, false) => Some(Action::Colonne),
        (0x44, true, false, false) => Some(Action::Favori),
        (0x48, true, false, false) => Some(Action::Historique),
        (TAB, true, maj, false) => Some(Action::Voisin(if maj { -1 } else { 1 })),
        (0x31..=0x39, true, false, false) => Some(Action::Rang(touche as usize - 0x30)),
        _ => None,
    }
}

// [CLA-03]
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn ecouter(vue: &Webview, agir: impl Fn(Action) + 'static + Send) -> tauri::Result<()> {
    use webview2_com::AcceleratorKeyPressedEventHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_KEY_EVENT_KIND, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
        COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};

    vue.with_webview(move |vue| {
        let suite = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, evenement| {
            let Some(evenement) = evenement else {
                return Ok(());
            };
            let mut genre = COREWEBVIEW2_KEY_EVENT_KIND::default();
            let mut touche = 0;
            let enfoncee = |t: u16| unsafe { GetKeyState(i32::from(t)) } < 0;
            unsafe {
                evenement.KeyEventKind(&mut genre)?;
                evenement.VirtualKey(&mut touche)?;
            }
            if genre != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                && genre != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
            {
                return Ok(());
            }
            let (ctrl, maj, alt) = (
                enfoncee(VK_CONTROL.0),
                enfoncee(VK_SHIFT.0),
                enfoncee(VK_MENU.0),
            );
            if let Some(action) = action(touche, ctrl, maj, alt) {
                unsafe { evenement.SetHandled(true)? };
                agir(action);
            }
            Ok(())
        }));
        let mut jeton = 0;
        if let Err(e) = unsafe {
            vue.controller()
                .add_AcceleratorKeyPressed(&suite, &mut jeton)
        } {
            eprintln!("R.H.O.M.B. : {e}");
        }
    })
}

#[cfg(not(windows))]
pub fn ecouter(_vue: &Webview, _agir: impl Fn(Action) + 'static + Send) -> tauri::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combinaisons() {
        assert_eq!(action(0x54, true, false, false), Some(Action::Nouveau));
        assert_eq!(action(0x54, true, true, false), Some(Action::Rouvrir));
        assert_eq!(action(0x09, true, true, false), Some(Action::Voisin(-1)));
        assert_eq!(action(0x39, true, false, false), Some(Action::Rang(9)));
        assert_eq!(action(0x54, false, false, false), None);
        assert_eq!(action(0x32, true, false, true), None);
    }
}
