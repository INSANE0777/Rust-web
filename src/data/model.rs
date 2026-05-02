use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Platform {
    Windows,
    Mac,
    Linux,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ReviewLabel {
    OverwhelminglyPositive,
    VeryPositive,
    Positive,
    MostlyPositive,
    Mixed,
    MostlyNegative,
    Negative,
    VeryNegative,
    OverwhelminglyNegative,
}

impl ReviewLabel {
    pub fn from_score(positive_pct: u8, total: u32) -> Self {
        match (positive_pct, total) {
            (95..=100, 500..) => Self::OverwhelminglyPositive,
            (80..=100, 50..=499) => Self::VeryPositive,
            (80..=100, 10..=49) => Self::Positive,
            (70..=79, 10..) => Self::MostlyPositive,
            (40..=69, 10..) => Self::Mixed,
            (20..=39, 10..) => Self::MostlyNegative,
            (0..=19, 500..) => Self::OverwhelminglyNegative,
            (0..=19, 50..=499) => Self::VeryNegative,
            (0..=19, 10..=49) => Self::Negative,
            _ => Self::Mixed,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OverwhelminglyPositive => "Overwhelmingly Positive",
            Self::VeryPositive => "Very Positive",
            Self::Positive => "Positive",
            Self::MostlyPositive => "Mostly Positive",
            Self::Mixed => "Mixed",
            Self::MostlyNegative => "Mostly Negative",
            Self::Negative => "Negative",
            Self::VeryNegative => "Very Negative",
            Self::OverwhelminglyNegative => "Overwhelmingly Negative",
        }
    }

    pub fn color_class(&self) -> &'static str {
        match self {
            Self::Mixed => "text-steam-review-mixed",
            Self::MostlyNegative | Self::Negative | Self::VeryNegative | Self::OverwhelminglyNegative => {
                "text-steam-review-negative"
            }
            _ => "text-steam-review-positive",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewScore {
    pub positive_percent: u8,
    pub total_reviews: u32,
    pub label: ReviewLabel,
    pub recent_label: ReviewLabel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Requirements {
    pub os: String,
    pub processor: String,
    pub memory: String,
    pub graphics: String,
    pub storage: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SystemRequirements {
    pub minimum: Requirements,
    pub recommended: Requirements,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dlc {
    pub id: u32,
    pub title: String,
    pub image: String,
    pub price: f64,
    pub discount_percent: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub id: u32,
    pub title: String,
    pub slug: String,
    pub header_capsule: String,
    pub main_capsule: String,
    pub small_capsule: String,
    pub screenshots: Vec<String>,
    pub trailer_url: Option<String>,
    pub description: String,
    pub developer: String,
    pub publisher: String,
    pub release_date: String,
    pub tags: Vec<String>,
    pub platforms: Vec<Platform>,
    pub price: f64,
    pub discount_percent: Option<u8>,
    pub review_score: ReviewScore,
    pub system_requirements: SystemRequirements,
    pub dlcs: Vec<Dlc>,
    pub is_free: bool,
    pub is_early_access: bool,
    pub is_new_release: bool,
    pub is_top_seller: bool,
}

impl Game {
    pub fn sale_price(&self) -> f64 {
        match self.discount_percent {
            Some(pct) => self.price * (1.0 - pct as f64 / 100.0),
            None => self.price,
        }
    }

    pub fn display_price(&self) -> String {
        if self.is_free {
            "Free".to_string()
        } else {
            format!("${:.2}", self.sale_price())
        }
    }

    pub fn original_price_display(&self) -> Option<String> {
        if self.discount_percent.is_some() && !self.is_free {
            Some(format!("${:.2}", self.price))
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSummary {
    pub id: u32,
    pub title: String,
    pub slug: String,
    pub small_capsule: String,
    pub tags: Vec<String>,
    pub platforms: Vec<Platform>,
    pub price: f64,
    pub discount_percent: Option<u8>,
    pub is_free: bool,
    pub is_top_seller: bool,
    pub review_label: ReviewLabel,
    pub review_percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartItem {
    pub game_id: u32,
    pub quantity: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WishlistItem {
    pub game_id: u32,
    pub added_date: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortBy {
    Relevance,
    Name,
    PriceAsc,
    PriceDesc,
    ReleaseDate,
    Reviews,
}

impl From<Game> for GameSummary {
    fn from(g: Game) -> Self {
        Self {
            id: g.id,
            title: g.title,
            slug: g.slug,
            small_capsule: g.small_capsule,
            tags: g.tags,
            platforms: g.platforms,
            price: g.price,
            discount_percent: g.discount_percent,
            is_free: g.is_free,
            is_top_seller: g.is_top_seller,
            review_label: g.review_score.label,
            review_percent: g.review_score.positive_percent,
        }
    }
}
