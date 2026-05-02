use leptos::prelude::*;
use crate::components::icons::*;
use crate::data::model::Platform;

#[component]
pub fn PlatformIcons(platforms: Vec<Platform>) -> impl IntoView {
    view! {
        <div class="flex items-center gap-1">
            {platforms.into_iter().map(|p| {
                let title = match p {
                    Platform::Windows => "Windows",
                    Platform::Mac => "macOS",
                    Platform::Linux => "Linux",
                };
                view! {
                    <span class="text-sm opacity-70" title=title>
                        {match p {
                            Platform::Windows => view! { <IconWindows class="w-4 h-4".to_string() /> }.into_any(),
                            Platform::Mac => view! { <IconApple class="w-4 h-4".to_string() /> }.into_any(),
                            Platform::Linux => view! { <IconLinux class="w-4 h-4".to_string() /> }.into_any(),
                        }}
                    </span>
                }
            }).collect_view()}
        </div>
    }
}
