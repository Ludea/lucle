use super::schema::{
    plugins, repositories, sql_types::UsersRepositoriesPermissionEnum, users, users_repositories,
};
use crate::rpc::luclerpc::{InstallPluginRequest, InstalledPlugin};
use chrono::NaiveDateTime;
use diesel::prelude::*;
use diesel::FromSqlRow;
use diesel::{
    deserialize::{self, FromSql},
    serialize::{self, IsNull, Output, ToSql},
    AsExpression,
};
use std::io::Write;

#[derive(Debug, Queryable, Selectable)]
#[diesel(table_name = users)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub password: String,
    pub email: String,
    pub created_at: NaiveDateTime,
    pub modified_at: NaiveDateTime,
    pub reset_token: Option<String>,
}

#[derive(Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub username: String,
    pub password: String,
    pub email: String,
    pub created_at: NaiveDateTime,
    pub modified_at: NaiveDateTime,
}

#[derive(Selectable, Queryable, Debug, PartialEq)]
#[diesel(table_name = repositories)]
pub struct Repository {
    pub id: i32,
    pub name: String,
    pub created_at: NaiveDateTime,
    pub platforms: String,
    pub plugins: String,
}

#[derive(Insertable)]
#[diesel(table_name = repositories)]
pub struct NewRepository {
    pub name: String,
    pub created_at: NaiveDateTime,
    pub platforms: String,
    pub plugins: String,
}

#[derive(Insertable, Selectable, Queryable, Debug, PartialEq)]
#[diesel(table_name = users_repositories)]
pub struct UsersRepositories {
    pub id: i32,
    pub user_id: i32,
    pub repository_name: String,
    pub permission: Permission,
}

#[derive(Insertable)]
#[diesel(table_name = users_repositories)]
pub struct NewUsersRepositories {
    pub user_id: i32,
    pub repository_name: String,
    pub permission: Permission,
}

#[derive(Debug, FromSqlRow, AsExpression, PartialEq, Clone)]
#[diesel(sql_type = UsersRepositoriesPermissionEnum)]
pub enum Permission {
    Write,
    Read,
    Pending,
}

impl ToSql<UsersRepositoriesPermissionEnum, diesel::mysql::Mysql> for Permission {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, diesel::mysql::Mysql>) -> serialize::Result {
        match *self {
            Permission::Read => out.write_all(b"read")?,
            Permission::Write => out.write_all(b"write")?,
            Permission::Pending => out.write_all(b"pending")?,
        }
        Ok(IsNull::No)
    }
}

impl FromSql<UsersRepositoriesPermissionEnum, diesel::mysql::Mysql> for Permission {
    fn from_sql(bytes: diesel::mysql::MysqlValue) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"read" => Ok(Permission::Read),
            b"write" => Ok(Permission::Write),
            b"pending" => Ok(Permission::Pending),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}

impl ToSql<UsersRepositoriesPermissionEnum, diesel::mariadb::Mariadb> for Permission {
    fn to_sql<'b>(
        &'b self,
        out: &mut Output<'b, '_, diesel::mariadb::Mariadb>,
    ) -> serialize::Result {
        match *self {
            Permission::Read => out.write_all(b"read")?,
            Permission::Write => out.write_all(b"write")?,
            Permission::Pending => out.write_all(b"pending")?,
        }
        Ok(IsNull::No)
    }
}

impl FromSql<UsersRepositoriesPermissionEnum, diesel::mariadb::Mariadb> for Permission {
    fn from_sql(bytes: diesel::mariadb::MariadbValue) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"read" => Ok(Permission::Read),
            b"write" => Ok(Permission::Write),
            b"pending" => Ok(Permission::Pending),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}

impl ToSql<UsersRepositoriesPermissionEnum, diesel::sqlite::Sqlite> for Permission {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, diesel::sqlite::Sqlite>) -> serialize::Result {
        let value = match *self {
            Permission::Read => "read",
            Permission::Write => "write",
            Permission::Pending => "pending",
        };
        out.set_value(value);
        Ok(IsNull::No)
    }
}

impl FromSql<UsersRepositoriesPermissionEnum, diesel::sqlite::Sqlite> for Permission {
    fn from_sql(value: diesel::sqlite::SqliteValue<'_, '_, '_>) -> deserialize::Result<Self> {
        match <String as FromSql<diesel::sql_types::Text, diesel::sqlite::Sqlite>>::from_sql(value)?
            .as_str()
        {
            "read" => Ok(Permission::Read),
            "write" => Ok(Permission::Write),
            "pending" => Ok(Permission::Pending),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}

impl ToSql<UsersRepositoriesPermissionEnum, diesel::pg::Pg> for Permission {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, diesel::pg::Pg>) -> serialize::Result {
        let value = match *self {
            Permission::Read => "read",
            Permission::Write => "write",
            Permission::Pending => "pending",
        };
        <str as ToSql<diesel::sql_types::Text, diesel::pg::Pg>>::to_sql(value, out)
    }
}

impl FromSql<UsersRepositoriesPermissionEnum, diesel::pg::Pg> for Permission {
    fn from_sql(value: diesel::pg::PgValue<'_>) -> deserialize::Result<Self> {
        match <String as FromSql<diesel::sql_types::Text, diesel::pg::Pg>>::from_sql(value)?
            .as_str()
        {
            "read" => Ok(Permission::Read),
            "write" => Ok(Permission::Write),
            "pending" => Ok(Permission::Pending),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}

impl diesel::sql_types::HasSqlType<UsersRepositoriesPermissionEnum>
    for crate::diesel::MultiBackend
{
    fn metadata(lookup: &mut Self::MetadataLookup) -> Self::TypeMetadata {
        crate::diesel::MultiBackend::lookup_sql_type::<UsersRepositoriesPermissionEnum>(lookup)
    }
}

impl ToSql<UsersRepositoriesPermissionEnum, crate::diesel::MultiBackend> for Permission {
    fn to_sql<'b>(
        &'b self,
        out: &mut Output<'b, '_, crate::diesel::MultiBackend>,
    ) -> serialize::Result {
        out.set_value((UsersRepositoriesPermissionEnum, self));
        Ok(IsNull::No)
    }
}

impl FromSql<UsersRepositoriesPermissionEnum, crate::diesel::MultiBackend> for Permission {
    fn from_sql(bytes: crate::diesel::MultiRawValue<'_>) -> deserialize::Result<Self> {
        bytes.from_sql::<Self, UsersRepositoriesPermissionEnum>()
    }
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = plugins)]
pub struct Plugin {
    pub id: i32,
    pub name: String,
    pub icon: String,
    pub author: String,
    pub version: String,
    pub category: String,
    pub price_type: String,
    pub description: String,
    pub tags: String, // JSON array stored as text: ["tag1","tag2"]
    pub downloads: i32,
    pub stars: i32,
    pub featured: bool,
    pub enabled: bool,
    pub installed_at: NaiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = plugins)]
pub struct NewPlugin {
    pub name: String,
    pub icon: String,
    pub author: String,
    pub version: String,
    pub category: String,
    pub price_type: String,
    pub description: String,
    pub tags: String, // serialized JSON: serde_json::to_string(&vec)?
    pub downloads: i32,
    pub stars: i32,
    pub featured: bool,
    pub enabled: bool,
}

#[derive(AsChangeset)]
#[diesel(table_name = plugins)]
pub struct UpdatePlugin {
    pub name: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub tags: Option<String>,
    pub downloads: Option<i32>,
    pub stars: Option<i32>,
    pub featured: Option<bool>,
    pub enabled: Option<bool>,
    pub price_type: Option<String>,
}

impl From<Plugin> for InstalledPlugin {
    fn from(p: Plugin) -> Self {
        let tags: Vec<String> = serde_json::from_str(&p.tags).unwrap_or_default();
        Self {
            name: p.name,
            icon: p.icon,
            author: p.author,
            version: p.version,
            category: p.category,
            price_type: p.price_type,
            description: p.description,
            tags,
            downloads: p.downloads,
            stars: p.stars,
            featured: p.featured,
            enabled: p.enabled,
            installed_at: p.installed_at.and_utc().timestamp(),
        }
    }
}

impl From<InstallPluginRequest> for NewPlugin {
    fn from(r: InstallPluginRequest) -> Self {
        Self {
            name: r.name,
            icon: r.icon,
            author: r.author,
            version: r.version,
            category: r.category,
            price_type: r.price_type,
            description: r.description,
            tags: serde_json::to_string(&r.tags).unwrap_or_default(),
            downloads: r.downloads,
            stars: r.stars,
            featured: r.featured,
            enabled: true,
        }
    }
}
