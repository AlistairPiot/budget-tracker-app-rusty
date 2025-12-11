use yew::prelude::*;

#[component]
fn App() -> Html {
    html! {
        <h1>{"Budget Tracker App"}</h1>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
