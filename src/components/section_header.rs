use leptos::prelude::*;

#[component]
pub fn SectionHeader(title: &'static str, href: Option<&'static str>) -> impl IntoView {
    view! {
        <div class="flex items-center justify-between mb-4 px-8">
            <h2 class="text-2xl font-bold text-white">{title}</h2>
            {href.map(|h| {
                view! {
                    <a href=h class="text-steam-accent text-sm hover:text-steam-neon transition-colors">
                        "See more \u{2192}"
                    </a>
                }
            })}
        </div>
    }
}
