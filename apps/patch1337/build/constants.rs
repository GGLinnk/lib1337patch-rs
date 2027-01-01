/// Architectures `embed-manifest` can write a manifest for.
pub(crate) const ARCHITECTURES: [&str; 3] = ["aarch64", "x86", "x86_64"];

/// Assembly of the default manifest that only a graphical program loads.
pub(crate) const GRAPHICAL_CONTROLS: &str = "Microsoft.Windows.Common-Controls";
