use dpi::analysis::ports::{PortInfo, PortServiceTable};
use dpi::analysis::vendor::OuiRadixTree;
use dpi::protocols::ethernet::mac::{MacAddress, Vendor};

#[derive(Clone)]
pub struct Lookup {
    pub port_service: PortServiceTable,
    pub vendors: OuiRadixTree,
    pub vendors_amount: usize,
}

// Embedded at compile time, so the client doesn't depend on its working directory
const PORTS_DATABASE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../resources/iana-port-service-database.csv"
));
const OUI_DATABASE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../resources/oui-database.txt"
));

impl Lookup {
    pub fn load() -> std::io::Result<Self> {
        let port_service =
            dpi::analysis::ports::read_database(PORTS_DATABASE.as_bytes())?;
        let (vendors, vendors_amount) =
            dpi::analysis::vendor::read_database(OUI_DATABASE.as_bytes())?;

        Ok(Self {
            port_service,
            vendors,
            vendors_amount,
        })
    }

    pub fn find_port(&self, port: u16) -> Option<&Vec<PortInfo>> {
        self.port_service.get(&port)
    }

    pub fn find_vendor(&self, mac: &MacAddress) -> Option<Vendor> {
        dpi::analysis::vendor::lookup_vendor(&self.vendors, mac)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedded_databases_load() {
        let lookup = Lookup::load().unwrap();
        assert!(!lookup.port_service.is_empty());
        assert!(lookup.vendors_amount > 0);
        assert!(lookup.find_port(53).is_some());
    }
}
