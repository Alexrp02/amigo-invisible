mod error;
mod gift;
mod home;
mod layout;
mod results;

pub use error::{error_page, not_found_page};
pub use gift::{gift_page, GiftView};
pub use home::{home_page, HomeView};
pub use results::{results_page, PlayerLinkView};
