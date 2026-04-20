#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

// 1. Struktur Data untuk menyimpan Pengeluaran (Expense)
#[contracttype]
#[derive(Clone, Debug)]
pub struct Expense {
    pub id: u64,
    pub description: String, // Contoh: "Makan Siang", "Beli Kuota"
    pub amount: u64,         // Nominal pengeluaran (misal: 50000)
}

// 2. Storage key untuk data expenses di dalam blockchain
const EXPENSE_DATA: Symbol = symbol_short!("EXPENSES");

#[contract]
pub struct ExpenseContract;

#[contractimpl]
impl ExpenseContract {
    // Fungsi READ: Mengambil semua data pengeluaran
    pub fn get_expenses(env: Env) -> Vec<Expense> {
        env.storage().instance().get(&EXPENSE_DATA).unwrap_or(Vec::new(&env))
    }

    // Fungsi CREATE: Menambahkan pengeluaran baru
    pub fn create_expense(env: Env, description: String, amount: u64) -> Expense {
        let mut expenses = Self::get_expenses(env.clone());
        
        // Bikin ID sederhana berdasarkan jumlah data saat ini
        let id = (expenses.len() as u64) + 1;
        
        let new_expense = Expense {
            id,
            description,
            amount,
        };

        expenses.push_back(new_expense.clone());
        
        // Simpan kembali data yang sudah di-update ke storage
        env.storage().instance().set(&EXPENSE_DATA, &expenses);
        
        new_expense
    }

    // Fungsi DELETE: Menghapus data pengeluaran berdasarkan ID
    // (Akan menghapus semua data dan menyimpan ulang yang tidak dihapus)
    pub fn delete_expense(env: Env, id: u64) {
        let expenses = Self::get_expenses(env.clone());
        let mut updated_expenses = Vec::new(&env);

        for expense in expenses.into_iter() {
            if expense.id != id {
                updated_expenses.push_back(expense);
            }
        }

        // Simpan array baru yang sudah tidak mengandung expense yang dihapus
        env.storage().instance().set(&EXPENSE_DATA, &updated_expenses);
    }
}