use std::env;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseEndpoint {
    pub env_var: &'static str,
    pub url: String,
}

pub fn required_database_url(env_var: &'static str) -> Result<DatabaseEndpoint, env::VarError> {
    let url = env::var(env_var)?;

    Ok(DatabaseEndpoint { env_var, url })
}

pub fn env_flag(env_var: &str) -> bool {
    matches!(
        env::var(env_var).as_deref(),
        Ok("1") | Ok("true") | Ok("TRUE") | Ok("yes") | Ok("YES")
    )
}
