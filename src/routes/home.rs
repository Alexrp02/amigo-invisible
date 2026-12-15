use maud::Html;

use crate::ui::{self, HomeView};

pub(super) async fn home() -> Html {
    ui::home_page(&HomeView::initial())
}
