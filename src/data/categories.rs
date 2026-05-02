use crate::data::model::Game;

#[derive(Debug, Clone)]
pub struct Category {
    pub slug: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// Returns the 14 browse / store categories.
pub fn all_categories() -> Vec<Category> {
    vec![
        Category { slug: "top-sellers",     name: "Top Sellers",     description: "Most popular games on the store right now" },
        Category { slug: "new-releases",    name: "New Releases",    description: "Recently released titles" },
        Category { slug: "upcoming",        name: "Upcoming",        description: "Games coming soon" },
        Category { slug: "specials",        name: "Specials",        description: "Games currently on sale or with special offers" },
        Category { slug: "free-to-play",    name: "Free to Play",    description: "Games that are free to download and play" },
        Category { slug: "early-access",    name: "Early Access",    description: "Games currently in development and available to play now" },
        Category { slug: "action",          name: "Action",          description: "Fast-paced action games" },
        Category { slug: "rpg",             name: "RPG",             description: "Role-playing games with deep stories and character progression" },
        Category { slug: "strategy",        name: "Strategy",        description: "Games that reward careful planning and tactics" },
        Category { slug: "indie",           name: "Indie",           description: "Independent games from small studios" },
        Category { slug: "adventure",       name: "Adventure",       description: "Exploration and story-driven adventure games" },
        Category { slug: "simulation",      name: "Simulation",      description: "Life, management and construction simulations" },
        Category { slug: "horror",          name: "Horror",          description: "Horror games to keep you up at night" },
        Category { slug: "fps",             name: "FPS",             description: "First-person shooters" },
    ]
}

/// Filter a game list by category slug.
///
/// The matching logic is intentionally simple — it checks boolean flags for
/// meta-categories and tag presence for genre categories.
pub fn games_for_category<'a>(games: &'a [Game], slug: &str) -> Vec<&'a Game> {
    games
        .iter()
        .filter(|g| match slug {
            "top-sellers"    => g.is_top_seller,
            "new-releases"   => g.is_new_release,
            "specials"       => g.discount_percent.is_some() && !g.is_free,
            "free-to-play"   => g.is_free,
            "early-access"   => g.is_early_access,
            "upcoming"       => false, // no upcoming flag yet; placeholder
            "action"         => has_tag(g, "action"),
            "rpg"            => has_tag(g, "rpg"),
            "strategy"       => has_tag(g, "strategy"),
            "indie"          => has_tag(g, "indie"),
            "adventure"      => has_tag(g, "adventure"),
            "simulation"     => has_tag(g, "simulation") || has_tag(g, "management") || has_tag(g, "city builder") || has_tag(g, "colony sim"),
            "horror"         => has_tag(g, "horror") || has_tag(g, "survival horror"),
            "fps"            => has_tag(g, "fps"),
            _                => false,
        })
        .collect()
}

fn has_tag(game: &Game, needle: &str) -> bool {
    let needle_lower = needle.to_lowercase();
    game.tags.iter().any(|t| t.to_lowercase() == needle_lower)
}
