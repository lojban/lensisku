# Pitfalls

## Local theme reloads

Stopping the package manager left Vite serving cached Tailwind styles on port 5173. The development wrapper must own the Vite process directly. Verify theme changes on the running app’s port, since a separate preview can load newer CSS.
