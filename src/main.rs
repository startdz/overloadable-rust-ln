use std::{
    cmp::Ordering,
    fmt::Debug,
    ops::{Add, Index},
};

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct User {
    id: u32,
    name: String,
}

struct Category {
    id: String,
    name: String,
}

impl Debug for Category {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // nama dari debug struct bebeas, tapi lebih baik samakan dengan nama structnya = Category.
        f.debug_struct("Category")
            .field("id", &self.id)
            .field("name", &self.name)
            .finish()
    }
}

struct MyVec(Vec<i32>);

impl Index<usize> for MyVec {
    type Output = i32;

    fn index(&self, idx: usize) -> &Self::Output {
        &self.0[idx]
    }
}

impl PartialEq for User {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

struct Apple {
    quantity: i32,
}

#[derive(Debug)]
struct Meters(f64);
#[derive(Debug)]
struct Kilometers(f64);

impl Add<Kilometers> for Meters {
    type Output = Meters;

    fn add(self, rhs: Kilometers) -> Meters {
        Meters(self.0 + rhs.0 * 1000.0)
    }
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    // impl Add for Point → artinya “Saya ingin operator + bisa digunakan untuk Point”.
    // type Output = Point; → hasil dari penjumlahan dua Point juga bertipe Point.
    // fn add(self, other: Point) -> Point → menentukan bagaimana dua Point dijumlahkan.
}

impl Add for Apple {
    type Output = Apple;

    fn add(self, rhs: Self) -> Self::Output {
        Apple {
            quantity: self.quantity + rhs.quantity,
        }
    }

    // self = objek yang lagi dipanggil metodenya ().
    // Self = ke nama Type nya
    // berarti dalam konteks fn ini, Self itu si Apple-nya, atau si type-nya (struct,enum) yg lagi di implementasi.
    // rhs itu singkatan dari Right Hand Side — alias operan di sebelah kanan tanda tambah ➕
    // a → Left Hand Side (lhs) = self
    // b → Right Hand Side (rhs) = parameter rhs
}

impl PartialEq for Apple {
    fn eq(&self, other: &Self) -> bool {
        self.quantity == other.quantity
    }
}

impl PartialOrd for Apple {
    // cara implement bawaan dari trait PartialOrd
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.quantity.partial_cmp(&other.quantity)
    }

    // cara manual
    // fn _partial_cmp_manual(&self, other: &Self) -> Option<Ordering> {
    //     if self.quantity < other.quantity {
    //         Some(Ordering::Less)
    //     } else if self.quantity > other.quantity {
    //         Some(Ordering::Greater)
    //     } else {
    //         Some(Ordering::Equal)
    //     }
    // }
}

// Option
fn double(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i * 3),
    }
}

// closure di parameter
fn print_with_filter(value: String, filter: fn(String) -> String) {
    let result = filter(value);
    println!("Result: {}", result)
}

// closure dari function
fn to_uppercase(value: String) -> String {
    value.to_uppercase()
}

// atau juga,
// Tipe F harus mengimplementasikan trait Fn yang menerima String dan mengembalikan String
fn print_with_filter_with_generic<F>(value: String, filter: F)
where
    F: Fn(String) -> String,
{
    let result = filter(value);
    println!("Result: {}", result);
}

fn main() {
    let a = Point { x: 2, y: 3 };
    let b = Point { x: 4, y: 1 };
    let c = a + b;

    println!("{:?}", c); // Point { x: 6, y: 4 }

    let apple1 = Apple { quantity: 10 };
    let apple2 = Apple { quantity: 20 };
    println!("Apple1 == Apple2 = {:?}", apple1 == apple2);
    println!("Apple1 > Apple2 = {:?}", apple1 > apple2);
    println!("Apple1 < Apple2 = {:?}", apple1 < apple2);

    let apple3 = apple1 + apple2;
    println!("Apple 3 = {:?}", apple3.quantity);

    let distance = Meters(500.0) + Kilometers(2.0);
    println!("{:?}", distance); // Meters(2500.0)

    let u1 = User {
        id: 1,
        name: "Fuad".into(),
    };
    let u2 = User {
        id: 1,
        name: "Budi".into(),
    };
    println!(
        "nama {} dengan {} apakah sama id nya ? {}",
        u1.name,
        u2.name,
        u1 == u2
    ); // true (karena id sama)

    let v = MyVec(vec![10, 20, 30]);
    println!("{}", v[1]); // 20

    // double option
    let double1 = double(Some(10));
    println!("Double: {:?}", double1);

    let double2 = double(None);
    println!("Double: {:?}", double2);

    let category = Category {
        id: String::from("GADGET"),
        name: String::from("SAMSUNG"),
    };
    println!("Debug Category: {:?}", category);

    // closure
    let sum: fn(i32, i32) -> i32 = |value1, value2| -> i32 { value1 + value2 };
    let result_sum = sum(120, 30);
    println!("Sum Closure: {}", result_sum);

    let kurang: fn(i32, i32) -> i32 = |value1, value2| -> i32 { value1 - value2 };
    let result_kurang = kurang(120, 30);
    println!("Sum Closure: {}", result_kurang);

    let nama_lengkap = String::from("fuad");
    print_with_filter(nama_lengkap, |value: String| -> String {
        value.to_uppercase()
    });

    let nama_lengkap_1 = String::from("fuad");
    print_with_filter(nama_lengkap_1, to_uppercase);
    // print_with_filter(nama_lengkap_1, |s| s.to_uppercase()); // cara langsung

    let nama_lengkap_2 = String::from("fuad");
    print_with_filter_with_generic(nama_lengkap_2, to_uppercase);
}

// Overloadable operators di Rust adalah kemampuan untuk membuat operator seperti +, -, *, /, ==, <, >, dll berperilaku khusus untuk tipe buatan sendiri (custom struct/enum).
// Rust tidak mengizinkan operator bebas diubah (kayak di C++). Sebaliknya, Rust punya trait standar di modul std::ops yang digunakan untuk mendefinisikan makna operator.
// Rust tidak benar-benar “mengubah” operator bawaan, tapi hanya menyediakan trait yang mewakili operator itu.
// ketika menulis a + b, di rust yang sebenarnya terjadi a.add(b)
// 🚫 Yang tidak bisa di-overload
// Rust tidak mengizinkan kamu menciptakan operator baru, misalnya @@ atau **=. Hanya operator yang sudah didefinisikan di std::ops yang bisa dioverload.

// optional values
// Option<T>, sebuah variable yang tidak wajib di isi, gunakan match untuk kondisi, jika None=defaultnya None,
// untuk ada, gunakan Some(T)

// comparing
// perbandingan di rust
// ada di module core:cmp
// PartialEq, PartialOrd, Eq, dll
// https://doc.rust-lang.org/core/cmp/index.html

// string manipulation

// Debug vs Display -> Formatter

// closure, fn tanpa nama, disimpan di variable, atau di parameter
// atau juga anonymous fucntion
// keuntungan closure sebagai parameter
