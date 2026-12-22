use crate::types::VideoInfo;

/// 速度达到该值（MB/s）即得满分 40 分
pub const SPEED_FULL_MBPS: f64 = 8.0;
/// 分辨率达到 1920x1080 像素即得满分 30 分
pub const RES_FULL_PIXELS: f64 = 1920.0 * 1080.0;
/// 目标显示宽高比 16:9
pub const TARGET_DAR: f64 = 16.0 / 9.0;

/// 速度分：0~40，越快越高，达到 SPEED_FULL_MBPS 封顶
pub fn speed_score(speed: f64) -> f64 {
    if !speed.is_finite() || speed <= 0.0 {
        return 0.0;
    }
    (speed / SPEED_FULL_MBPS).min(1.0) * 40.0
}

/// 分辨率分：0~30，按像素数相对 1080p，达到 1080p 封顶；拿不到给一半(15)
pub fn resolution_score(v: &VideoInfo) -> f64 {
    match (v.width, v.height) {
        (Some(w), Some(h)) => ((w as f64 * h as f64) / RES_FULL_PIXELS).min(1.0) * 30.0,
        _ => 15.0,
    }
}

/// 长宽比分：0~30，越接近 16:9 越高；按相对偏差线性衰减；拿不到给一半(15)
pub fn dar_score(v: &VideoInfo) -> f64 {
    match v.dar {
        Some((n, d)) if d > 0 => {
            let ratio = n as f64 / d as f64;
            let dev = (ratio - TARGET_DAR).abs() / TARGET_DAR;
            (1.0 - dev).max(0.0) * 30.0
        }
        _ => 15.0,
    }
}

/// 总分 = 速度 40 + 分辨率 30 + 长宽比 30
pub fn total_score(speed: f64, v: &VideoInfo) -> f64 {
    speed_score(speed) + resolution_score(v) + dar_score(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_video_gives_half() {
        let v = VideoInfo::default();
        assert_eq!(resolution_score(&v), 15.0);
        assert_eq!(dar_score(&v), 15.0);
    }

    #[test]
    fn perfect_source_scores_full() {
        let v = VideoInfo {
            width: Some(1920),
            height: Some(1080),
            dar: Some((16, 9)),
        };
        assert!((speed_score(8.0) - 40.0).abs() < 1e-6);
        assert!((resolution_score(&v) - 30.0).abs() < 1e-6);
        assert!((dar_score(&v) - 30.0).abs() < 1e-6);
        assert!((total_score(8.0, &v) - 100.0).abs() < 1e-6);
    }
}
