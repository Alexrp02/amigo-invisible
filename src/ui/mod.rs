mod error;
mod gift;
mod home;
mod layout;
mod results;
mod waves;

pub use error::{error_page, not_found_page};
pub use gift::{gift_page, GiftView};
pub use home::{error_banner, home_page, HomeView};
pub use results::{results_page, PlayerLinkView};
