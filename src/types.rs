#[derive(Clone, Debug, PartialEq)]
pub struct Transaction {
    pub id: u64,
    pub wallet: String,
    pub value: u64,
}

#[derive(Clone, Debug)]
pub struct Batch {
    pub batch_id: u64,
    pub transactions: Vec<Transaction>,
}