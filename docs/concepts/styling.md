# Styling (`.adon.css`)

adon uses the **`.adon.css`** extension (`ADR-0004`) for a lean, predictable
styling dialect compiled directly into the Rust engine's style table. Using
`.adon.css` unambiguously signals adon's dialect to editors and linters while
deliberately leaving out web layout pitfalls like `float`, `!important`, and
specificity wars.

```css
/* styles/global.adon.css */
:root {
  $primary: #4f46e5;
  $surface: #ffffff;
  $radius: 12;
}

.card {
  padding: 16;
  background: $surface;
  border-radius: $radius;
  shadow: sm;
}

.card:pressed {
  scale: 0.98;
}

@dark {
  .card {
    background: #1c1c24;
  }
}

@media (width < 600) {
  .card {
    padding: 12;
  }
}

@ios {
  .card {
    shadow: none;
  }
}
```

## Core concepts

| Feature | Behaviour |
| --- | --- |
| **Design tokens (`$name`)** | Declared in `:root`; swapped dynamically at runtime for light, dark, and high-contrast themes. |
| **Interactive states** | `:pressed`, `:hover`, `:focused`, `:disabled` trigger smooth engine-driven transitions. |
| **Platform & responsive rules** | `@media`, `@dark`, `@light`, `@high-contrast`, `@ios`, `@android`, `@web`, `@desktop`. |
| **Units** | Logical density-independent pixels written as clean numbers (`padding: 16`). |
| **Automatic scoping** | Files in `styles/` (e.g. `styles/global.adon.css`) apply globally; `screens/login.adon.css` applies only to `Login`. |
