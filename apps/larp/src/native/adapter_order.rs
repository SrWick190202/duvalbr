// Original DUVALBR changes © 2026 SrWick190202. See ATTRIBUTION.md, section 7(b).
use std::cmp::Reverse;

/// DXGI can list an integrated GPU ahead of an external one, even for HIGH_PERFORMANCE.
/// Use only the descriptor here: probing UMA with a device would open the wrong GPU first.
pub(crate) fn preference(vendor: u32, vram: usize, shared: usize, model: &str) -> (bool, Reverse<usize>) {
    let name = || model.to_ascii_lowercase().replace("(tm)", "").replace('™', "");
    let integrated = match vendor {
        0x8086 => {
            let name = name();
            // Shared memory grows with system RAM even on discrete Arc A/B cards.
            name.contains("uhd") || name.contains("iris") || name.contains("arc graphics")
                || (vram < 6 << 30 && (name.contains("arc") || vram <= shared / 2))
        }
        0x1002 => {
            let name = name();
            name.contains("radeon graphics") || name.contains("radeon vega") && name.ends_with(" graphics")
                || name.split_once("radeon ").is_some_and(|(_, model)| {
                    // Integrated models such as 680M and 780M. RX and Pro names keep their tier.
                    matches!(model.as_bytes(), [b'0'..=b'9', b'0'..=b'9', b'0'..=b'9', b'm', ..])
                })
        }
        _ => false,
    };
    (integrated || vram < 2 << 30, Reverse(vram))
}
