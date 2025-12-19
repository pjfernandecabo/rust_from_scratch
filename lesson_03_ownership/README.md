# Lección 3: Ownership, Borrowing y Slices

Esta lección cubre el concepto más importante y único de Rust: el sistema de **Ownership** (Propiedad). Este sistema permite a Rust garantizar la seguridad de la memoria sin necesitar un Garbage Collector (como en Java/Python) y sin la gestión manual peligrosa (como en C/C++).

## 📚 Teoría Resumida

### 1. Ownership (Propiedad)
- Cada valor en Rust tiene una variable "dueña".
- Solo puede haber un dueño a la vez.
- Cuando el dueño sale del ámbito (*scope*), el valor se elimina (*drop*).

```rust
{
    let s = String::from("hola"); // s es el dueño
} // aquí s sale del scope y la memoria se libera
```

### 2. Move Semantics (Mover)
Al asignar una variable compleja (heap) a otra, Rust **mueve** la propiedad. La variable original deja de ser válida.

```rust
let s1 = String::from("hola");
let s2 = s1; // s1 muere, s2 es el nuevo dueño.
// println!("{}", s1); // Error!
```

### 3. Borrowing (Préstamo)
Podemos prestar valores usando referencias (`&`).

- **Referencias inmutables (`&T`)**: Solo lectura. Puedes tener muchas a la vez.
- **Referencias mutables (`&mut T`)**: Lectura/Escritura. Solo puedes tener UNA a la vez (para evitar *data races*).

### 4. Slices (`&str`)
Son referencias a una parte de un String. Son muy eficientes porque no copian datos, solo apuntan a la memoria existente.

---

## 🛠️ Proyecto: Text Chunking para RAG

En un sistema RAG (Retrieval-Augmented Generation), necesitamos dividir documentos grandes en trozos pequeños ("chunks") para convertirlos en vectores.

Si tenemos un documento de 10MB y creamos 10,000 chunks copiando el texto (`String`), duplicamos la memoria usada (20MB total).

Si usamos **Slices** (`&str`), los chunks son solo punteros al texto original. El consumo de memoria es casi 0 adicional, sin importar cuántos chunks creemos.

### Código del Proyecto
El archivo `src/main.rs` demuestra estos dos enfoques:
1. `split_text_owned`: Retorna `Vec<String>`. Ineficiente, copia datos.
2. `split_text_borrowed`: Retorna `Vec<&str>`. Eficiente, zero-copy.

### Ejecución

```bash
# Ejecutar los ejemplos teóricos
cargo run --bin theory

# Ejecutar el código del proyecto RAG
cargo run --bin lesson_03_ownership
```

---

## ✍️ Ejercicio Hands-On

Modifica `src/main.rs` para mejorar la función `split_text_borrowed`:

1.  Añade un filtro para ignorar frases muy cortas (ej. menos de 3 caracteres).
2.  Intenta devolver un `Vec<&str>` donde las frases estén en mayúsculas.
    *   *Spoiler/Reflexión:* ¿Puedes hacerlo devolviendo `&str`? ¿O necesitas devolver `String`? (Pista: Si modificas el texto, necesitas nueva memoria, así que necesitas `String`).

Esto te ayudará a entender cuándo puedes usar referencias (lectura) y cuándo necesitas ownership (escritura/transformación).
