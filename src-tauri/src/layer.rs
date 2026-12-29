//! Decides where widgets belong in the window stack. No Windows calls here, so it is testable anywhere.

/// What has focus right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Foreground {
    Desktop,
    /// Taskbar, Start menu, or one of our own widgets.
    Shell,
    App,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Desktop,
    App,
    Ignored,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layer {
    Bottom,
    AboveDesktop,
}

/// `stack` is ordered topmost first. `None` means leave the widgets where they are.
pub fn decide(foreground: Foreground, stack: &[Kind]) -> Option<Layer> {
    match foreground {
        Foreground::Shell => None,
        Foreground::App => Some(Layer::Bottom),
        Foreground::Desktop => match stack.iter().find(|kind| **kind != Kind::Ignored) {
            Some(Kind::Desktop) => Some(Layer::AboveDesktop),
            _ => Some(Layer::Bottom),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn show_desktop_lifts_widgets_above_the_raised_desktop() {
        let stack = [Kind::Ignored, Kind::Desktop, Kind::App];
        assert_eq!(decide(Foreground::Desktop, &stack), Some(Layer::AboveDesktop));
    }

    #[test]
    fn clicking_the_wallpaper_keeps_widgets_behind_open_windows() {
        let stack = [Kind::Ignored, Kind::App, Kind::Desktop];
        assert_eq!(decide(Foreground::Desktop, &stack), Some(Layer::Bottom));
    }

    #[test]
    fn a_focused_app_or_game_is_never_covered() {
        let stack = [Kind::Ignored, Kind::Desktop];
        assert_eq!(decide(Foreground::App, &stack), Some(Layer::Bottom));
    }

    #[test]
    fn start_menu_does_not_move_widgets() {
        assert_eq!(decide(Foreground::Shell, &[Kind::Desktop]), None);
    }

    #[test]
    fn an_empty_stack_falls_back_to_the_bottom() {
        assert_eq!(decide(Foreground::Desktop, &[]), Some(Layer::Bottom));
    }
}
