# User-imported art

Battlemap Studio stores imported images next to the app / repo root:

```
user-assets/
  objects/       PNG/JPEG/WebP → Object tool palette
  floors/        PNG/JPEG/WebP → Floor brush palette
  backgrounds/   PNG/JPEG/WebP → Maps tab / underlay
```

Files are copied here on **File → Import …** or when you **drop an image** on the window (imports as Object). They are re-scanned on every launch.

Shipped sample art remains under `assets/test-pack/` and `assets/placeholders/`.
