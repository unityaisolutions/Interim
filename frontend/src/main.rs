use yew::prelude::*;
use yew_router::prelude::*;

mod components;
mod services;
mod types;

use components::{landing::Landing, chat_room::ChatRoom};
use types::AppRoute;

#[function_component(App)]
fn app() -> Html {
    html! {
        <BrowserRouter>
            <Switch<AppRoute> render={switch} />
        </BrowserRouter>
    }
}

fn switch(routes: AppRoute) -> Html {
    match routes {
        AppRoute::Home => html! { <Landing /> },
        AppRoute::Room { id } => html! { <ChatRoom room_id={id} /> },
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}