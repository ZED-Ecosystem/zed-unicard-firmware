#[derive(Debug, Clone)]
pub struct UniCardDevice {
    pub card_id: String,
    pub nfc_enabled: bool,
    pub offline_balance: u128,
    pub is_locked: bool,
}

impl UniCardDevice {
    pub fn new(id: &str, initial_offline_balance: u128) -> Self {
        Self {
            card_id: id.to_string(),
            nfc_enabled: true,
            offline_balance: initial_offline_balance,
            is_locked: false,
        }
    }

    /// Simulates off-grid NFC tap-to-pay transaction on the UniCard hardware
    pub fn process_nfc_tap(&mut self, amount: u128, merchant_id: &str) -> Result<(), &'static str> {
        if self.is_locked {
            return Err("UniCard is locked. NFC chip disabled.");
        }
        if !self.nfc_enabled {
            return Err("NFC transceiver hardware interface inactive.");
        }
        if self.offline_balance < amount {
            return Err("Insufficient off-grid reserve balance on UniCard storage.");
        }

        self.offline_balance -= amount;
        println!("[NFC TRANSCEIVER TAP] Paid {} ZED to Merchant {}", amount, merchant_id);
        println!(" -> Remaining Off-Grid UniCard Balance: {} ZED", self.offline_balance);
        Ok(())
    }
}

fn main() {
    println!("=== ZED UniCard Hardware Embedded Firmware ===");
    let mut unicard = UniCardDevice::new("UNICARD-9940-A2", 5_000);

    println!("Card ID: {}", unicard.card_id);
    println!("NFC Interface Active: {}", unicard.nfc_enabled);
    println!("Off-Grid Vault Balance: {} ZED", unicard.offline_balance);

    // Simulate physical NFC payment tap
    unicard.process_nfc_tap(250, "MERCHANT_POS_882").unwrap();
}
