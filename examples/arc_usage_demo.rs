//! Demonstration of the improved register_arc! macro
//! Now takes raw values and creates Arc internally

use global_registry::{register_arc, get, TypeRegistry};

#[derive(Debug, Clone)]
struct DatabaseConnection {
    host: String,
    port: u16,
    connected: bool,
}

impl DatabaseConnection {
    fn new(host: &str, port: u16) -> Self {
        Self {
            host: host.to_string(),
            port,
            connected: false,
        }
    }
    
    fn connect(&mut self) {
        self.connected = true;
        println!("Connected to {}:{}", self.host, self.port);
    }
    
    fn is_connected(&self) -> bool {
        self.connected
    }
}

fn main() {
    println!("=== Arc Registration Demo ===\n");
    
    // Create a database connection - just a regular value
    let mut db_conn = DatabaseConnection::new("localhost", 5432);
    db_conn.connect();
    
    println!("Original connection: {:?}", db_conn);
    
    // Register using the improved register_arc! macro
    // It now takes the raw value and creates Arc::new() internally
    register_arc!(DatabaseConnection, db_conn)
        .expect("Failed to register database connection");
    
    println!("✓ Database connection registered with Arc");
    
    // Retrieve the Arc<DatabaseConnection>
    let arc_conn = get!(DatabaseConnection)
        .expect("Failed to get database connection");
    
    println!("Retrieved connection: {:?}", arc_conn);
    println!("Connection status: {}", arc_conn.is_connected());
    
    // Show that it's actually an Arc by cloning it
    let arc_conn2 = arc_conn.clone();
    println!("Cloned Arc - same data: {:?}", arc_conn2);
    
    // Verify they point to the same data
    use std::sync::Arc;
    println!("Same Arc instance: {}", Arc::ptr_eq(&arc_conn, &arc_conn2));
    
    // Clean up
    TypeRegistry::global().clear().unwrap();
    println!("\n✓ Registry cleared");
}