/*
dbus-send --session --print-reply \
      --dest=org.awesomewm.awful \
      / org.awesomewm.awful.Remote.Eval \
      string:'return 1+1'

double 2
*/

use serde::{Deserialize, Serialize};
use thiserror::Error;
use zbus::blocking::Connection;
use zbus::proxy;

const GET_CLIENTS_LUA: &str = include_str!("eval/clients.lua");

#[derive(Error, Debug)]
pub enum AwesomeError {
    #[error("DBus error: {0}")]
    DBus(#[from] zbus::Error),
    #[error("JSON parsing error: {0}")]
    JSON(#[from] serde_json::Error),
}

type Result<T> = std::result::Result<T, AwesomeError>;

#[proxy(
    interface = "org.awesomewm.awful.Remote",
    default_service = "org.awesomewm.awful",
    default_path = "/"
)]
trait AwesomeEval {
    fn eval(&self, code: &str) -> Result<String>;
}

pub struct Awesome {
    proxy: AwesomeEvalProxyBlocking<'static>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Client {
    pub name: String,
    pub class: String,
    pub pid: u32,
    pub screen: u32,
    pub tags: Vec<String>,
}

impl Awesome {
    pub fn new() -> Result<Self> {
        let connection = Connection::session()?;
        let proxy = AwesomeEvalProxyBlocking::new(&connection)?;
        Ok(Self { proxy })
    }

    fn eval(&self, code: &str) -> Result<String> {
        let res = self.proxy.eval(code)?;
        Ok(res)
    }

    pub fn clients(&self) -> Result<Vec<Client>> {
        let result = self.eval(GET_CLIENTS_LUA)?;
        println!("Raw result: {}", result);
        let clients: Vec<Client> = serde_json::from_str(&result)?;
        Ok(clients)
    }
}
