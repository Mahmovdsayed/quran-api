use std::{ collections::HashMap, sync::Arc };
use tokio::sync::{ Mutex, Notify };

pub struct SingleFlight {
    in_flight: Arc<Mutex<HashMap<String, Arc<Notify>>>>,
}

pub enum FlightRole {
    Leader(FlightGuard),
    Follower(Arc<Notify>),
}

pub struct FlightGuard {
    key: String,
    notify: Arc<Notify>,
    in_flight: Arc<Mutex<HashMap<String, Arc<Notify>>>>,
}

impl Drop for FlightGuard {
    fn drop(&mut self) {
        let notify = self.notify.clone();
        let key = self.key.clone();
        let in_flight = self.in_flight.clone();
        if let Ok(mut guard) = in_flight.try_lock() {
            guard.remove(&key);
            notify.notify_waiters();
        } else {
            tokio::spawn(async move {
                let mut guard = in_flight.lock().await;
                guard.remove(&key);
                notify.notify_waiters();
            });
        }
    }
}

impl Default for SingleFlight {
    fn default() -> Self {
        Self::new()
    }
}

impl SingleFlight {
    pub fn new() -> Self {
        Self {
            in_flight: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn enter(&self, key: &str) -> FlightRole {
        let mut guard = self.in_flight.lock().await;
        if let Some(notify) = guard.get(key) {
            return FlightRole::Follower(notify.clone());
        }
        let notify = Arc::new(Notify::new());
        guard.insert(key.to_owned(), notify.clone());
        FlightRole::Leader(FlightGuard {
            key: key.to_owned(),
            notify,
            in_flight: self.in_flight.clone(),
        })
    }
}
