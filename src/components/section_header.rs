use leptos::prelude::*;
use crate::components::icons::*;

#[component]
pub fn SectionHeader(title: &'static str, href: Option<&'static str>) -> impl IntoView {
    view! {
        <div class="flex items-center justify-between mb-4 px-8">
            <h2 class="text-2xl font-bold text-gradient" data-animate="text-reveal">{title}</h2>
            {href.map(|h| {
                view! {
                    <a href=h class="text-steam-accent text-sm hover:text-steam-neon transition-colors">
                        "See more " <IconArrowRight class="w-4 h-4".to_string() />
                    </a>
                }
            })}
        </div>
    }
}
