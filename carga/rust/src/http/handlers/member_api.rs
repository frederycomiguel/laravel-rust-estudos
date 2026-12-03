use laravel::model::create;
use laravel::prelude::*;

use crate::models::Member;

#[laravel::input(fills = Member)]
#[validate(anyone)]
pub struct NewMember {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
}

pub async fn index() -> laravel::Result<Json<Vec<Member>>> {
    let members = Member::query().order_by(Member::id.desc()).limit(50).get().await?;

    Ok(Json(members.into_iter().collect()))
}

pub async fn show(member: Member) -> Json<Member> {
    Json(member)
}

pub async fn store(Valid(input): Valid<NewMember>) -> laravel::Result<Json<Member>> {
    let member = create!(Member { ..input }).await?;

    Ok(Json(member))
}
