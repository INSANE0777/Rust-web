use leptos::prelude::*;
use crate::data::model::Platform;

#[component]
pub fn PlatformIcons(platforms: Vec<Platform>) -> impl IntoView {
    view! {
        <div class="flex items-center gap-1">
            {platforms.into_iter().map(|p| {
                let (icon, title) = match p {
                    Platform::Windows => ("\u{1FA9F}", "Windows"),
                    Platform::Mac => ("\u{1F34E}", "macOS"),
                    Platform::Linux => ("\u{1F427}", "Linux"),
                };
                view! {
                    <span class="text-sm opacity-70" title=title>{icon}</span>
                }
            }).collect_view()}
        </div>
    }
}
