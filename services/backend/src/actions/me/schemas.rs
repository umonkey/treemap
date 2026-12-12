use crate::actions::user::UserRead;
use crate::domain::iam::ActorRights;
use crate::domain::user::User;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct MeRead {
    pub user: UserRead,
    pub email: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

impl MeRead {
    pub fn from_domain(user: User, rights: ActorRights) -> Self {
        let mut permissions: Vec<String> = rights.permissions.into_iter().collect();
        permissions.sort();

        Self {
            email: user.email.clone(),
            user: UserRead::from_domain(user),
            roles: rights.roles,
            permissions,
        }
    }
}
