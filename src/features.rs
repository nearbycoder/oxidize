use laravel::feature::flag;

use crate::models::{User, VerifiedKind};

#[flag]
pub fn long_form_posts(user: &User) -> bool {
    user.verified_kind != VerifiedKind::None
}

#[flag]
pub fn scheduled_posting(_user: &User) -> bool {
    true
}

#[flag]
pub fn gif_uploads(_user: &User) -> bool {
    true
}

#[flag]
pub fn mcp_access(_user: &User) -> bool {
    true
}
