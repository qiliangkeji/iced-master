//! Use the built-in theme and styles.
pub mod miuix;
pub mod palette;

pub use palette::Palette;

use crate::Color;

use std::borrow::Cow;
use std::fmt;
use std::sync::{Arc, LazyLock};

/// A built-in theme.
#[derive(Debug, Clone, PartialEq)]
pub enum Theme {
    /// The built-in Miuix light variant.
    MiuixLight,
    /// The built-in Miuix dark variant.
    MiuixDark,
    /// A [`Theme`] that uses a [`Custom`] palette.
    Custom(Arc<Custom>),
}

impl Theme {
    /// A list with all the defined themes.
    pub const ALL: &'static [Self] = &[Self::MiuixLight, Self::MiuixDark];

    /// Creates a new custom [`Theme`] from the given [`Seed`](palette::Seed).
    pub fn custom(name: impl Into<Cow<'static, str>>, seed: palette::Seed) -> Self {
        Self::custom_with_fn(name, seed, Palette::generate)
    }

    /// Creates a new custom [`Theme`] from the given [`Seed`](palette::Seed), with
    /// a custom generator of a [`Palette`].
    pub fn custom_with_fn(
        name: impl Into<Cow<'static, str>>,
        palette: palette::Seed,
        generate: impl FnOnce(palette::Seed) -> Palette,
    ) -> Self {
        Self::Custom(Arc::new(Custom::with_fn(name, palette, generate)))
    }

    /// Returns the [`Palette`] of the [`Theme`].
    pub fn palette(&self) -> &palette::Palette {
        static MIUIX_LIGHT: LazyLock<Palette> =
            LazyLock::new(|| miuix::palette(&miuix::LIGHT));
        static MIUIX_DARK: LazyLock<Palette> =
            LazyLock::new(|| miuix::palette(&miuix::DARK));

        match self {
            Self::MiuixLight => &MIUIX_LIGHT,
            Self::MiuixDark => &MIUIX_DARK,
            Self::Custom(custom) => &custom.palette,
        }
    }

    /// Returns the Miuix tokens of the [`Theme`], if it is a Miuix theme.
    pub fn miuix(&self) -> Option<&'static miuix::Tokens> {
        miuix::tokens(self)
    }

    /// Returns the [`Seed`](palette::Seed) of the [`Theme`].
    pub fn seed(&self) -> palette::Seed {
        match self {
            Self::MiuixLight => palette::Seed::LIGHT,
            Self::MiuixDark => palette::Seed::DARK,
            Self::Custom(custom) => custom.seed,
        }
    }
}

impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A [`Theme`] with a customized [`Palette`].
#[derive(Debug, Clone, PartialEq)]
pub struct Custom {
    name: Cow<'static, str>,
    seed: palette::Seed,
    palette: Palette,
}

impl Custom {
    /// Creates a [`Custom`] theme from the given [`Seed`](palette::Seed).
    pub fn new(name: impl Into<Cow<'static, str>>, seed: palette::Seed) -> Self {
        Self::with_fn(name, seed, Palette::generate)
    }

    /// Creates a [`Custom`] theme from the given [`Seed`](palette::Seed) with
    /// a custom generator of a [`Palette`].
    pub fn with_fn(
        name: impl Into<Cow<'static, str>>,
        seed: palette::Seed,
        generate: impl FnOnce(palette::Seed) -> Palette,
    ) -> Self {
        Self {
            name: name.into(),
            seed,
            palette: generate(seed),
        }
    }
}

impl fmt::Display for Custom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// A theme mode, denoting the tone or brightness of a theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// No specific tone.
    #[default]
    None,
    /// A mode referring to themes with light tones.
    Light,
    /// A mode referring to themes with dark tones.
    Dark,
}

/// The base style of a theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    /// The background [`Color`] of the application.
    pub background_color: Color,

    /// The default text [`Color`] of the application.
    pub text_color: Color,
}

/// The default blank style of a theme.
pub trait Base: 'static {
    /// Returns the default theme for the preferred [`Mode`].
    fn default(preference: Mode) -> Self;

    /// Returns the [`Mode`] of the theme.
    fn mode(&self) -> Mode;

    /// Returns the default base [`Style`] of the theme.
    fn base(&self) -> Style;

    /// Returns the [`Seed`](palette::Seed) of the theme.
    ///
    /// This may be used by the runtime to recreate a [`Theme`] for
    /// debugging purposes; like displaying performance metrics or devtools.
    fn seed(&self) -> Option<palette::Seed>;

    /// Returns the unique name of the theme.
    ///
    /// This name may be used to efficiently detect theme
    /// changes in some widgets.
    fn name(&self) -> &str;
}

impl Base for Theme {
    fn default(preference: Mode) -> Self {
        use std::env;
        use std::sync::OnceLock;

        static SYSTEM: OnceLock<Option<Theme>> = OnceLock::new();

        let system = SYSTEM.get_or_init(|| {
            let name = env::var("ICED_THEME").ok()?;

            Theme::ALL
                .iter()
                .find(|theme| theme.to_string() == name)
                .cloned()
        });

        if let Some(system) = system {
            return system.clone();
        }

        match preference {
            Mode::None | Mode::Light => Self::MiuixLight,
            Mode::Dark => Self::MiuixDark,
        }
    }

    fn mode(&self) -> Mode {
        if self.palette().is_dark {
            Mode::Dark
        } else {
            Mode::Light
        }
    }

    fn base(&self) -> Style {
        default(self)
    }

    fn seed(&self) -> Option<palette::Seed> {
        match self {
            Self::MiuixLight | Self::MiuixDark => None,
            _ => Some(self.seed()),
        }
    }

    fn name(&self) -> &str {
        match self {
            Self::MiuixLight => "Miuix Light",
            Self::MiuixDark => "Miuix Dark",
            Self::Custom(custom) => &custom.name,
        }
    }
}

/// The default [`Style`] of a built-in [`Theme`].
pub fn default(theme: &Theme) -> Style {
    let palette = theme.palette();

    Style {
        background_color: palette.background.base.color,
        text_color: palette.background.base.text,
    }
}
