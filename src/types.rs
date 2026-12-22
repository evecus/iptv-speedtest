/// 单个 IPTV 频道（名称 + 地址）
#[derive(Debug, Clone)]
pub struct Channel {
    pub name: String,
    pub url: String,
}

/// 从视频流探测到的画面信息。全部为 None 表示探测失败。
#[derive(Debug, Clone, Copy, Default)]
pub struct VideoInfo {
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// 显示宽高比（分子, 分母），例如 (16, 9)
    pub dar: Option<(u32, u32)>,
}

impl VideoInfo {
    pub fn res_string(&self) -> Option<String> {
        match (self.width, self.height) {
            (Some(w), Some(h)) => Some(format!("{}x{}", w, h)),
            _ => None,
        }
    }

    pub fn dar_string(&self) -> Option<String> {
        self.dar.map(|(n, d)| format!("{}:{}", n, d))
    }
}

/// 一个经过测速的 API 源
#[derive(Debug, Clone)]
pub struct SourceResult {
    pub host: String,
    pub match_type: String,
    pub source: String,
    pub speed: f64,
    pub video: VideoInfo,
    pub channels: Vec<Channel>,
}

/// 可输出的完整播放列表条目
#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub url: String,
    pub content: String, // 完整的 #EXTINF + URL 块
    pub index: usize,    // 越小优先级越高
    pub speed: f64,      // MB/s
    pub video: VideoInfo,
    pub score: f64,      // 综合评分（速度40+分辨率30+长宽比30）
}
