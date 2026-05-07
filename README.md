# 🐦 Picaflor

![Picaflor Logo](assets/Picaflor.png)

**Picaflor** es una herramienta de escritorio construida con Tauri, React y Bootstrap 5. Analiza proyectos de código, detecta tecnologías, genera resúmenes estructurados y los deja listos para pegar en un chat con IA. En lugar de pasar 60 archivos uno por uno, Picaflor genera un solo texto que cualquier modelo de lenguaje puede entender de inmediato.

---

## 📸 Vista Previa

<p align="center">
  <img src="assets/view.png" alt="Picaflor" width="700px" style="border-radius: 15px; border: 1px solid #1e293b; box-shadow: 0 10px 15px -3px rgba(0, 0, 0, 0.3);">
</p>

---

## ✨ Características Principales

- **Apertura de carpeta** → Diálogo nativo del sistema operativo
- **Árbol visual moderno** → Íconos, expansión/colapso y botón de estado por archivo
- **Inclusión/exclusión** → Clic en el botón de estado de cada nodo, o botones globales `None` / `All`
- **Backend en Rust** → Escaneo rápido, detección de tecnologías, generación de resumen
- **Detección automática** → `package.json`, `requirements.txt`, `pyproject.toml`, `tsconfig.json`, `vite.config.*`, carpeta `src-tauri`
- **3 modos de resumen:**
  - `summary` → Estructura, tecnologías y propósito por archivo
  - `hybrid` → Summary + código de archivos clave
  - `full` → Todo el código de todos los archivos incluidos
- **Editor de salida** → Textarea editable antes de copiar o guardar
- **Copiar** → Directo al portapapeles
- **Guardar** → Diálogo nativo para exportar como `.md` o `.txt`
- **Nombre del proyecto** → Campo editable que se incluye en el resumen
- **Contexto adicional** → Campo opcional para agregar objetivo o instrucciones extra
- **Tema claro / oscuro** → Botón dedicado con persistencia visual en la sesión
- **Diseño glassmorphism** → Gradientes, blur y colores modernos

---

## 🛠️ Stack Tecnológico

| Capa | Tecnología |
|------|-----------|
| Desktop wrapper | Tauri v2 |
| Frontend | React 18 + TypeScript |
| UI | Bootstrap 5 |
| Iconos | Bootstrap Icons |
| Estado | Zustand |
| Build frontend | Vite |
| Backend | Rust |
| Escaneo | crate `ignore` (respeta `.gitignore`) |
| Serialización | `serde` + `serde_json` |
| TOML | crate `toml` |
| Regex | crate `regex` |
| Diálogos | `tauri-plugin-dialog` |

---

## 🚀 Requisitos

Antes de compilar necesitas:

- **Node.js** (LTS recomendado)
- **Rust** → [rustup.rs](https://rustup.rs)
- **Visual Studio Build Tools 2022** con el workload **Desktop development with C++**

---

## 📦 Instalación desde binario

- `Picaflor_0.1.0_x64-setup.exe` → Instalador NSIS recomendado
- `Picaflor_0.1.0_x64_en-US.msi` → Instalador MSI alternativo

---

## 🔧 Desarrollo

```bash
npm install
npm run tauri:dev
```

**Build de producción:**
```bash
npm run tauri:build
```

Los instaladores quedan en `src-tauri/target/release/bundle/`.

> **Nota:** la carpeta `src-tauri/target/` es generada en tiempo de compilación. Pesa varios GB y no se sube a Git (ya está en `.gitignore`).

---

## 🔄 Flujo de trabajo

```
1. Abre Picaflor
2. Open → selecciona la carpeta del proyecto
3. Revisa el árbol → excluye lo que no necesitas
4. None / All para exclusión o inclusión masiva
5. Escribe el nombre del proyecto y contexto opcional
6. Elige el modo: summary, hybrid o full
7. Run → el backend en Rust genera el resumen
8. Edita si quieres
9. Copy → pega el resultado en el chat con la IA
```

---

## 🎨 Sistema de colores del árbol

| Estado | Color del nombre | Botón |
|--------|-----------------|-------|
| Incluido | Blanco / gris claro | Gris semitransparente |
| Excluido | Rojo suave | Rojo semitransparente |
| Parcial (carpeta) | Amarillo | Amarillo semitransparente |

---

## 🖱️ Botones de acción

| Botón | Color | Acción |
|-------|-------|--------|
| 📂 | Azul | Abrir carpeta |
| ↻ | Índigo | Releer carpeta |
| ▶ | Verde | Generar resumen |
| ⎘ | Violeta | Copiar al portapapeles |
| ↓ | Cyan | Guardar como .md |
| ☀/🌙 | Gris | Cambiar tema |

---

## 📂 Estructura del Proyecto

```text
picaflor/
├── assets/
│   ├── Picaflor.ico
│   ├── Picaflor.png
│   └── view.png
├── src/
│   ├── components/
│   │   ├── EditorPanel.tsx   # Panel derecho con inputs y textarea
│   │   ├── Topbar.tsx        # Barra superior con acciones y modo
│   │   └── TreeExplorer.tsx  # Árbol de archivos interactivo
│   ├── store/
│   │   └── useAppStore.ts    # Estado global con Zustand
│   ├── utils/
│   │   └── tree.ts           # Construcción del árbol de nodos
│   ├── App.tsx               # Componente raíz
│   ├── index.css             # Estilos globales y glassmorphism
│   ├── main.tsx              # Entry point React
│   ├── types.ts              # Tipos TypeScript compartidos
│   └── vite-env.d.ts
├── src-tauri/
│   ├── capabilities/
│   │   └── default.json      # Permisos de Tauri
│   ├── icons/
│   │   ├── icon.ico
│   │   └── icon.png
│   ├── src/
│   │   ├── analyzer.rs       # Detección de tecnologías y dependencias
│   │   ├── lib.rs            # Comandos Tauri expuestos al frontend
│   │   ├── main.rs           # Entry point Tauri
│   │   ├── models.rs         # Estructuras de datos compartidas
│   │   ├── scanner.rs        # Escaneo del sistema de archivos
│   │   └── summary.rs        # Generación del resumen en texto
│   ├── build.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── index.html
├── package.json
├── tsconfig.json
└── vite.config.ts
```

---

## 🔗 Versiones de Picaflor

| Versión | Stack | Descripción |
|---------|-------|-------------|
| **Picaflor Python** | Python + CustomTkinter | Ligera, portable, sin compilación |
| **Picaflor** (esta) | Tauri + React + Bootstrap 5 | App nativa moderna con backend Rust |

---

## 👤 Autor

Desarrollado con ❤️ en Chile por **CoipoNorte**.
> "Un poquito del sure en el norte de Chile"
