#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, String, Map, Vec, symbol_short};

#[derive(Clone)]
#[contracttype]
pub struct InvoiceRecord {
    pub invoice_id: String,
    pub hash: String,
    pub timestamp: u64,
    pub owner: String,
}

#[contract]
pub struct InvoiceProof;

#[contractimpl]
impl InvoiceProof {
    pub fn store_invoice(env: Env, invoice_id: String, hash: String, owner: String) {
        let key = symbol_short!("record");
        let mut records: Map<String, InvoiceRecord> = env.storage().instance().get(&key).unwrap_or_else(|| Map::new(&env));
        
        if records.contains_key(invoice_id.clone()) {
            panic!("Invoice ID already exists");
        }
        
        let timestamp = env.ledger().timestamp();
        let record = InvoiceRecord {
            invoice_id: invoice_id.clone(),
            hash,
            timestamp,
            owner,
        };
        records.set(invoice_id, record);
        env.storage().instance().set(&key, &records);
    }
    
    pub fn verify_invoice(env: Env, invoice_id: String) -> Option<InvoiceRecord> {
        let key = symbol_short!("record");
        let records: Map<String, InvoiceRecord> = env.storage().instance().get(&key).unwrap_or_else(|| Map::new(&env));
        records.get(invoice_id)
    }
    
    pub fn get_all_invoices(env: Env) -> Vec<InvoiceRecord> {
        let key = symbol_short!("record");
        let records: Map<String, InvoiceRecord> = env.storage().instance().get(&key).unwrap_or_else(|| Map::new(&env));
        let mut result = Vec::new(&env);
        for record in records.values() {
            result.push_back(record);
        }
        result
    }
    
    pub fn delete_invoice(env: Env, invoice_id: String, caller: String) {
        let key = symbol_short!("record");
        let mut records: Map<String, InvoiceRecord> = env.storage().instance().get(&key).unwrap_or_else(|| Map::new(&env));
        if let Some(record) = records.get(invoice_id.clone()) {
            if record.owner != caller {
                panic!("Only owner can delete invoice");
            }
            records.remove(invoice_id);
            env.storage().instance().set(&key, &records);
        } else {
            panic!("Invoice not found");
        }
    }
}