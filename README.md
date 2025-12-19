# 🦀 Curso Práctico de Rust — *Learning by Doing*

Bienvenido al curso **Rust desde cero**, diseñado especialmente para ingenieros y programadores con experiencia en otros lenguajes (como Python, C++ o Go) que quieran aprender Rust **con enfoque práctico**.

El objetivo es **aprender Rust construyendo**, entendiendo cada concepto mediante ejemplos y ejercicios guiados, hasta llegar a desarrollar una aplicación real que integre **Rust + Python + IA**.

## 🛠️ Proyecto: Rusty-RAG

A lo largo del curso, construiremos **"Rusty-RAG"**, un motor de búsqueda vectorial ligero y eficiente. Empezaremos con conceptos básicos y, lección a lección, iremos añadiendo componentes:

1.  **Ingesta de datos**: Procesamiento de texto eficiente.
2.  **Motor Vectorial**: Estructuras de datos para almacenar vectores.
3.  **Índice en Memoria**: Búsqueda rápida y gestión de memoria.
4.  **Concurrencia**: Búsquedas paralelas.
5.  **Bindings de Python**: Usar nuestro motor desde Python para integrarlo con LLMs.

---

## 🚀 Estructura del Curso

El curso está dividido en **10 lecciones** progresivas. Las lecciones 3-10 se centran en la construcción del proyecto **Rusty-RAG**.

| Lección | Tema Principal | Aplicación al Proyecto (Rusty-RAG) |
|----------|----------------|------------------|
| **0** | Introducción y fundamentos básicos | Setup del entorno |
| **1** | Variables, mutabilidad y tipos de datos | Conceptos básicos |
| **2** | Funciones y control de flujo | Lógica básica |
| **3** | **Ownership, Borrowing y Lifetimes** | **Procesamiento de Texto (Chunking)**: Gestión eficiente de memoria al dividir documentos. |
| **4** | **Structs y Enums** | **Modelado de Datos**: Definición de `Document`, `Vector` y `DistanceMetric`. |
| **5** | **Collections y Strings** | **Base de Datos en Memoria**: Almacenamiento eficiente de vectores y metadatos (`Vec`, `HashMap`). |
| **6** | **Result, Option y manejo de errores** | **Robustez**: Manejo de archivos corruptos y dimensiones incorrectas de vectores. |
| **7** | **Módulos, Crates y organización** | **Arquitectura**: Reestructuración del proyecto en librerías y módulos. |
| **8** | **Concurrencia y asincronía** | **Motor de Búsqueda Paralelo**: Calcular distancias en múltiples hilos para mayor velocidad. |
| **9** | **Integración con Python e IA** | **PyO3 Bindings**: Exponer nuestro motor Rust como una librería de Python. |
| **10** | **Proyecto final** | **RAG Completo**: Script en Python usando `rusty_rag` + OpenAI/Llama para responder preguntas. |

---

## 🧰 Instalación de Rust

1. **Instala Rust con rustup (recomendado):**

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Verifica la instalación:**

    ```bash
    rustc --version
    cargo --version
    ```

3. **Actualiza Rust cuando lo necesites:**

    ```bash
    rustup update
    ```

## 🏗️ Estructura del Proyecto

```css
rust-learning-by-doing/
│
├── lesson_00_intro/
├── lesson_01_variables/
├── lesson_02_functions/
├── lesson_03_ownership/  <-- (Nuevo)
│
└── README.md
```

Para ejecutar una lección (ejemplo lección 3):

```bash
cd lesson_03_ownership
cargo run         # Ejecuta el proyecto principal (RAG)
cargo run --bin theory # Ejecuta los ejemplos teóricos
```

## 🔄 Flujo de trabajo con Git

Este repositorio usa una estructura basada en GitFlow simplificado para aprendizaje:

- **`main`**: Versión estable.
- **`dev`**: Rama de desarrollo.
- **`feature/leccion-XX`**: Ramas de trabajo para cada lección.

## 🧪 Requisitos Previos

- Conocimientos básicos de programación (Python, C++, Go…)
- Tener instalado Rust y cargo
- Editor recomendado: VSCode con extensión rust-analyzer

## 🧠 Filosofía del curso

- **Learning by doing**: Aprenderás Rust construyendo un motor de búsqueda real.
- **Incremental**: Cada lección añade una pieza al puzzle.
- **Híbrido**: Teoría explicada con ejemplos simples + Aplicación real al proyecto.

## 📄 Licencia

Este proyecto se distribuye bajo la MIT License.

## 💡 Recomendaciones adicionales

- Usa `cargo fmt` para formatear tu código.
- Usa `cargo clippy` para linting y sugerencias.
- Explora la documentación con `cargo doc --open`.
