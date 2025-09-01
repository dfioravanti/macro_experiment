use serde::{Deserialize, Serialize};
use serde_json;
use hello_world_macro::as_constant_structs;

#[as_constant_structs(const_type="struct", const_value=r#"{ "type": "cash", "currency": "EUR" }"#)]
#[derive(Debug, PartialEq)]
pub struct CashPaymentMethod;

#[derive(Serialize, Deserialize, Debug)]
pub struct Transaction {
    pub payment_method: CashPaymentMethod,
    pub amount: f64,
}

fn main() {

    let transaction = Transaction {
        payment_method: CashPaymentMethod,
        amount: 42.50,
    };

    let json_output = serde_json::to_string_pretty(&transaction).unwrap();
    println!("Serialized JSON:\n{}", json_output);

    let valid_json = r#"{
        "payment_method": { "type": "cash", "currency": "EUR" },
        "amount": 100.0
    }"#;
    let deserialized_ok: Transaction = serde_json::from_str(valid_json).unwrap();
    println!("\nSuccessfully deserialized: {:?}", deserialized_ok);
}

