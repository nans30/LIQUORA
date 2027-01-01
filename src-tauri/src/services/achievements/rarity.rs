pub const INKO_PERFECT_EXTERNAL_KEY: &str = "__liquora_inko_perfect__";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RarityTier {
    Bronze,
    Silver,
    Gold,
    Diamond,
    Legendary,
    Inko,
    Unknown,
}

impl RarityTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bronze => "bronze",
            Self::Silver => "silver",
            Self::Gold => "gold",
            Self::Diamond => "diamond",
            Self::Legendary => "legendary",
            Self::Inko => "inko",
            Self::Unknown => "unknown",
        }
    }

    pub fn xp_value(self) -> i64 {
        match self {
            Self::Bronze => 10,
            Self::Silver => 25,
            Self::Gold => 50,
            Self::Diamond => 100,
            Self::Legendary => 200,
            Self::Inko => 500,
            Self::Unknown => 0,
        }
    }

    pub fn is_rare(self) -> bool {
        matches!(self, Self::Diamond | Self::Legendary | Self::Inko)
    }

    pub fn from_percent(global_unlock_percent: Option<f64>) -> Self {
        let Some(pct) = global_unlock_percent else {
            return Self::Unknown;
        };
        if !pct.is_finite() || pct < 0.0 {
            return Self::Unknown;
        }
        if pct >= 50.0 {
            Self::Bronze
        } else if pct >= 25.0 {
            Self::Silver
        } else if pct >= 10.0 {
            Self::Gold
        } else if pct >= 1.0 {
            Self::Diamond
        } else {
            Self::Legendary
        }
    }

    pub fn parse_tier(raw: &str) -> Self {
        match raw.trim().to_lowercase().as_str() {
            "bronze" => Self::Bronze,
            "silver" => Self::Silver,
            "gold" => Self::Gold,
            "diamond" => Self::Diamond,
            "legendary" => Self::Legendary,
            "inko" => Self::Inko,
            _ => Self::Unknown,
        }
    }
}

pub fn compute_level_from_xp(total_xp: i64) -> i64 {
    (total_xp.max(0) / 500) + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rarity_thresholds_and_xp_match_liquora_spec() {
        assert_eq!(RarityTier::from_percent(Some(78.4)), RarityTier::Bronze);
        assert_eq!(RarityTier::from_percent(Some(50.0)), RarityTier::Bronze);
        assert_eq!(RarityTier::Bronze.xp_value(), 10);

        assert_eq!(RarityTier::from_percent(Some(49.99)), RarityTier::Silver);
        assert_eq!(RarityTier::from_percent(Some(25.0)), RarityTier::Silver);
        assert_eq!(RarityTier::Silver.xp_value(), 25);

        assert_eq!(RarityTier::from_percent(Some(24.9)), RarityTier::Gold);
        assert_eq!(RarityTier::from_percent(Some(10.0)), RarityTier::Gold);
        assert_eq!(RarityTier::Gold.xp_value(), 50);

        assert_eq!(RarityTier::from_percent(Some(9.99)), RarityTier::Diamond);
        assert_eq!(RarityTier::from_percent(Some(1.0)), RarityTier::Diamond);
        assert_eq!(RarityTier::Diamond.xp_value(), 100);
        assert!(RarityTier::Diamond.is_rare());

        assert_eq!(RarityTier::from_percent(Some(0.99)), RarityTier::Legendary);
        assert_eq!(RarityTier::from_percent(Some(0.0)), RarityTier::Legendary);
        assert_eq!(RarityTier::Legendary.xp_value(), 200);
        assert!(RarityTier::Legendary.is_rare());

        assert_eq!(RarityTier::Inko.xp_value(), 500);
        assert!(RarityTier::Inko.is_rare());

        assert_eq!(RarityTier::from_percent(None), RarityTier::Unknown);
        assert_eq!(RarityTier::from_percent(Some(-5.0)), RarityTier::Unknown);
        assert_eq!(RarityTier::Unknown.xp_value(), 0);
        assert!(!RarityTier::Unknown.is_rare());
    }

    #[test]
    fn level_scales_cleanly_from_xp() {
        assert_eq!(compute_level_from_xp(0), 1);
        assert_eq!(compute_level_from_xp(499), 1);
        assert_eq!(compute_level_from_xp(500), 2);
        assert_eq!(compute_level_from_xp(1250), 3);
    }
}
