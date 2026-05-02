use leptos::prelude::*;

#[component]
pub fn StatsBar() -> impl IntoView {
    let stats = vec![
        ("50+", "Games"),
        ("12", "Categories"),
        ("95%", "Avg Rating"),
        ("24/7", "Available"),
    ];

    view! {
        <div class="py-12 px-8" data-animate="fade-up">
            <div class="max-w-4xl mx-auto grid grid-cols-2 md:grid-cols-4 gap-8 text-center">
                {stats.into_iter().map(|(num, label)| {
                    view! {
                        <div class="space-y-2">
                            <div class="text-4xl font-bold text-gradient">{num}</div>
                            <div class="text-steam-text-secondary text-sm uppercase tracking-wider">{label}</div>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
