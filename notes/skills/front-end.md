# Front-End, HTML, and CSS

### Front-End, HTML, and CSS
- **Front-end workflow**: Skip `cargo check`, `cargo test`, and `./test` for front-end-only changes. Use `./lint --quick` to check JS/TS types.
- **No Node.js dependencies**: Never install Node.js packages in the application; a `node_modules` directory must never exist. External dev-only tools (`tsc` for fast linter runs, Playwright for browser testing) are permitted outside the repository, but must never be application dependencies or required for correct linting.
- **Design system**: Follow and update [docs/design-system.md](docs/design-system.md) when adding UI components.
- **Semantic HTML**: Use proper semantic tags (`<h2>`, `<h3>`, `<button>`) and ensure high-contrast, accessible text styling. Never use faux-headers (e.g., `<span>` with utility classes) or redundant classes (use `<button>`, not `<button class="button">`).
- **Stylesheets over utility classes**: Never add non-layout Tailwind/EncreCSS utility styles (font size, weight, letter spacing, or colors like `text-xs`, `font-bold`, `text-gray-500`, `tracking-wider`) to templates; rely on the project-wide stylesheet. Most templates should only need widget positioning CSS unless introducing a new themeable widget component.
- **Component styles**: Do not create ad-hoc component styling; add missing shared concepts (e.g., `.btn-secondary`, `.btn-secondary.selected`) to the appropriate component CSS file.
- **Assets & units**: Use icon assets instead of inline SVG where available. Avoid inline JavaScript or CSS in templates. Prefer `rem` units over `px` or `em`. Avoid `!important` in CSS; fix selector precedence instead.

