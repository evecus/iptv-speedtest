use crate::types::VideoInfo;
use poppy_h264::{find_annex_b_nals, Sps};

/// H.264 Table E-1：aspect_ratio_idc 1..=13 对应的 SAR（分子, 分母）
const SAR_TABLE: [(u32, u32); 13] = [
    (1, 1),
    (12, 11),
    (10, 11),
    (16, 11),
    (40, 33),
    (24, 11),
    (20, 11),
    (32, 11),
    (80, 33),
    (18, 11),
    (15, 11),
    (64, 33),
    (160, 99),
];

/// 从一段可能包含 Annex-B H.264 的字节流里探测分辨率与显示宽高比。
/// 找到第一个可成功解析的 SPS 即返回；解析不到时各字段为 None。
pub fn probe_video(buf: &[u8]) -> VideoInfo {
    let mut info = VideoInfo::default();
    for nal in find_annex_b_nals(buf) {
        // SPS 的 NAL unit type = 7
        if nal.len() < 2 || (nal[0] & 0x1f) != 7 {
            continue;
        }
        let sps = match Sps::parse(nal) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let w = sps.display_width();
        let h = sps.display_height();
        if w == 0 || h == 0 {
            continue;
        }
        info.width = Some(w);
        info.height = Some(h);
        info.dar = compute_dar(w, h, sps.vui.as_ref());
        break;
    }
    info
}

/// 由 SPS 的 VUI 计算显示宽高比 DAR = (w * sar_w) : (h * sar_h)，再约分。
fn compute_dar(w: u32, h: u32, vui: Option<&poppy_h264::sps::VuiParameters>) -> Option<(u32, u32)> {
    let vui = vui?;
    if !vui.aspect_ratio_info_present {
        return None;
    }
    let sar = match vui.aspect_ratio_idc {
        0 => return None, // Unspecified
        255 => (vui.sar_width, vui.sar_height), // Extended_SAR
        1..=13 => SAR_TABLE[(vui.aspect_ratio_idc - 1) as usize],
        14 => return Some((4, 3)), // 这些 idc 直接给出 DAR
        15 => return Some((3, 2)),
        16 => return Some((2, 1)),
        _ => return None,
    };
    if sar.0 == 0 || sar.1 == 0 {
        return None;
    }
    let num = w as u64 * sar.0 as u64;
    let den = h as u64 * sar.1 as u64;
    let g = gcd(num, den);
    if g == 0 {
        return None;
    }
    Some(((num / g) as u32, (den / g) as u32))
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sps_resolution() {
        // 标准 1920x1080 High profile SPS（来自 poppy-h264 自带测试）
        let stream: &[u8] = &[
            0x00, 0x00, 0x00, 0x01, 0x67, 0x64, 0x00, 0x1F, 0xAC, 0xD9, 0x40, 0x78, 0x02,
            0x27, 0xE5, 0xC0, 0x44, 0x00, 0x00, 0x03, 0x00, 0x04, 0x00, 0x00, 0x03, 0x00,
            0xF0, 0x36, 0x82, 0x21, 0x1B,
        ];
        let info = probe_video(stream);
        assert_eq!(info.width, Some(1920));
        assert_eq!(info.height, Some(1080));
    }
}
