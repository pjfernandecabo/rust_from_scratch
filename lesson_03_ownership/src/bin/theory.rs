fn main() {
    println!("🦀 Lección 3: Ownership, Borrowing y Slices (Teoría)");
    println!("---------------------------------------------------");

    // 1️⃣ OWNERSHIP (Propiedad)
    // Regla: Cada valor tiene un dueño. Solo un dueño a la vez.
    // Cuando el dueño sale del ámbito (scope), el valor se limpia (drop).

    let s1 = String::from("Hola");
    let s2 = s1; // MOVE: s1 deja de ser válida. La propiedad pasa a s2.

    // println!("s1: {}", s1); // ❌ Error: value borrowed here after move
    println!("s2: {} (Ahora soy el dueño)", s2);

    // Si queremos copiar datos profundos (heap), usamos clone()
    let s3 = s2.clone();
    println!("s2: {}, s3: {} (Ambos existen)", s2, s3);

    println!("\n---------------------------------------------------");

    // 2️⃣ BORROWING (Préstamo)
    // Podemos prestar referencias (&) sin transferir la propiedad.

    // Préstamo Inmutable (&T)
    // Puedes tener infinitas referencias inmutables simultáneas.
    let len = calculate_length(&s2); // Le prestamos s2, no se la damos.
    println!("La longitud de '{}' es {}.", s2, len);

    // Préstamo Mutable (&mut T)
    // Solo puedes tener UNA referencia mutable a la vez (y ninguna inmutable activa).
    let mut s4 = String::from("Rust");
    change_string(&mut s4);
    println!("s4 modificada: {}", s4);

    println!("\n---------------------------------------------------");

    // 3️⃣ SLICES (Rebanadas)
    // Referencias a una secuencia contigua de elementos en una colección.

    let text = String::from("Hola Mundo Rust");
    let hello = &text[0..4]; // Slice de los primeros 4 bytes
    let world = &text[5..10];

    println!("Original: {}", text);
    println!("Slice 1: {}", hello);
    println!("Slice 2: {}", world);

    // Tip: Los String literals son slices (&str)
    let literal: &str = "Soy un slice estático";
    println!("Literal: {}", literal);
}

fn calculate_length(s: &String) -> usize {
    s.len()
    // s no se elimina aquí, porque no tenemos la propiedad, solo una referencia.
}

fn change_string(some_string: &mut String) {
    some_string.push_str(" es genial");
}
