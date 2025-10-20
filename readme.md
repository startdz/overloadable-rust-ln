| Operator             | Trait                             | Method yang harus diimplementasikan |
| -------------------- | --------------------------------- | ----------------------------------- |
| `+`                  | `std::ops::Add`                   | `add(self, rhs) -> Output`          |
| `-`                  | `std::ops::Sub`                   | `sub(self, rhs) -> Output`          |
| `*`                  | `std::ops::Mul`                   | `mul(self, rhs) -> Output`          |
| `/`                  | `std::ops::Div`                   | `div(self, rhs) -> Output`          |
| `%`                  | `std::ops::Rem`                   | `rem(self, rhs) -> Output`          |
| `==` / `!=`          | `std::cmp::PartialEq`             | `eq` / `ne`                         |
| `<`, `>`, `<=`, `>=` | `std::cmp::PartialOrd`            | `partial_cmp`                       |
| `[]`                 | `std::ops::Index` / `IndexMut`    | `index`                             |
| `()`                 | `std::ops::Fn`, `FnMut`, `FnOnce` | `call`                              |
| `*value`             | `std::ops::Deref`                 | `deref`                             |
| `&value`             | `std::ops::DerefMut`              | `deref_mut`                         |


| Operator             | Trait                   | Deskripsi             |
| -------------------- | ----------------------- | --------------------- |
| `+`                  | `Add`                   | Penjumlahan           |
| `-`                  | `Sub`                   | Pengurangan           |
| `*`                  | `Mul`                   | Perkalian             |
| `/`                  | `Div`                   | Pembagian             |
| `%`                  | `Rem`                   | Sisa bagi             |
| `==`, `!=`           | `PartialEq`             | Perbandingan kesamaan |
| `<`, `>`, `<=`, `>=` | `PartialOrd`            | Perbandingan urutan   |
| `[]`                 | `Index`, `IndexMut`     | Akses elemen          |
| `*`, `&`             | `Deref`, `DerefMut`     | Dereference pointer   |
| `()`                 | `Fn`, `FnMut`, `FnOnce` | Pemanggilan fungsi    |


| Kata   | Arti                                                               | Biasanya muncul di           | Contoh             |
| ------ | ------------------------------------------------------------------ | ---------------------------- | ------------------ |
| `self` | **instance saat ini** (nilai objek sekarang)                       | di dalam method              | `fn print(&self)`  |
| `Self` | **nama tipe** dari struct/enum/trait yang sedang diimplementasikan | di definisi atau return type | `fn new() -> Self` |

https://doc.rust-lang.org/core/ops/index.html


# 🧠 1. String dan &str itu beda jenis tipe data

| Tipe     | Nama lengkap          | Disimpan di mana                                                                     | Bisa diubah?             | Kepemilikan             |
| -------- | --------------------- | ------------------------------------------------------------------------------------ | ------------------------ | ----------------------- |
| `String` | `std::string::String` | **data di heap**, tapi **pointer di stack**                                          | ✅ Bisa diubah (growable) | ✅ Punya ownership       |
| `&str`   | string slice          | **data bisa di mana aja (biasanya static atau heap)**, pointer & length-nya di stack | ❌ Tidak bisa diubah      | ❌ Tidak punya ownership |

```rust 
let s = String::from("hello");
```
Secara internal kira-kira begini:
Stack:
+---------------------------+
| s (String)                |
|  - ptr --->────────────┐  |
|  - len: 5              |  |
|  - capacity: 5         |  |
+---------------------------+
             │
             ▼
Heap:
+---------------------------+
| 'h' 'e' 'l' 'l' 'o'       |
+---------------------------+

```rust
let owned: String = String::from("hello"); // heap allocation
let slice: &str = &owned;                  // borrow ke heap
let literal: &str = "world";               // data di static memory

```

| Hal                   | `String`                   | `&str`                                    |
| --------------------- | -------------------------- | ----------------------------------------- |
| Ukuran tetap di stack | ✅ (pointer, len, capacity) | ✅ (pointer, len)                          |
| Data teks di heap     | ✅                          | ❌ (bisa di static/heap tergantung sumber) |
| Bisa diubah           | ✅                          | ❌                                         |
| Punya ownership       | ✅                          | ❌                                         |
