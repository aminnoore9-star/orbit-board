// TEMP bisect stub — real table is in /tmp on the dev box and in git history.
use super::tokens::{h, Spec};
use super::{ThemeFamily, ThemeKind};

pub(crate) fn spec(_theme: ThemeKind) -> Spec {
    Spec {
        label: "Bisect",
        family: ThemeFamily::Orbit,
        source: "bisect",
        dark: true,
        bg: h(0x101010),
        surface: h(0x181818),
        key: h(0x202020),
        hover: h(0x282828),
        accent: h(0x7aa2f7),
        text: h(0xf0f0f0),
        muted: h(0xa0a0a0),
        rounding: 10.0,
    }
}

pub(crate) const FAMILIES: &[ThemeFamily] = &[ThemeFamily::Orbit];
