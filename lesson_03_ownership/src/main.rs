fn main() {
    println!("🛠️ Rusty-RAG: Módulo de Procesamiento de Texto");
    println!("==============================================");

    // Simulamos un documento de entrada (raw text)
    let raw_text = String::from("Rust es rápido. Rust es seguro. Rust es útil para IA.");

    // --- ENFOQUE 1: Usando Strings (Owned) ---
    // Ineficiente: Crea nuevas copias de cada frase en el Heap.
    println!("\n[1] Chunking con copias (Owned Strings):");
    let chunks_owned = split_text_owned(&raw_text);
    for (i, chunk) in chunks_owned.iter().enumerate() {
        println!("  Chunk {}: '{}' (Address: {:p})", i, chunk, chunk.as_ptr());
    }

    // --- ENFOQUE 2: Usando Slices (Borrowed) ---
    // Eficiente: Solo crea "vistas" (punteros + longitud) al texto original.
    // Cero asignaciones de memoria adicionales para el texto.
    println!("\n[2] Chunking con referencias (Borrowed Slices):");
    let chunks_borrowed = split_text_borrowed(&raw_text);
    for (i, chunk) in chunks_borrowed.iter().enumerate() {
        println!("  Chunk {}: '{}' (Address: {:p})", i, chunk, chunk.as_ptr());
    }

    // Verificamos que las direcciones de memoria sean iguales al original en el caso 2
    println!("\nDirección texto original: {:p}", raw_text.as_ptr());
    if let Some(first_chunk) = chunks_borrowed.first() {
        println!(
            "Dirección primer slice:   {:p} (¡Coincide!)",
            first_chunk.as_ptr()
        );
    }

    println!("\n✅ Conclusión: Usar slices (&str) ahorra memoria en sistemas RAG masivos.");
}

// ❌ Enfoque Ineficiente: Retorna un Vector de nuevas Strings
// Cada 'String' aquí es una nueva asignación en memoria.
fn split_text_owned(text: &String) -> Vec<String> {
    let mut chunks = Vec::new();
    // 'split' devuelve slices, pero nosotros los convertimos a String (copia profunda)
    for sentence in text.split(". ") {
        if !sentence.is_empty() {
            let clean_sentence = sentence.trim_end_matches('.');
            chunks.push(clean_sentence.to_string()); // ⚠️ ALLOCATION
        }
    }
    chunks
}

// ✅ Enfoque Eficiente: Retorna un Vector de Slices (&str)
// Los slices apuntan al 'text' original. Tienen el mismo lifetime que 'text'.
fn split_text_borrowed(text: &str) -> Vec<&str> {
    let mut chunks = Vec::new();
    for sentence in text.split(". ") {
        if !sentence.is_empty() {
            // Limpiamos el punto final si quedó pegado (split rudimentario)
            let clean_sentence = sentence.trim_end_matches('.');
            chunks.push(clean_sentence); // ✅ ZERO-COPY
        }
    }
    chunks
}
