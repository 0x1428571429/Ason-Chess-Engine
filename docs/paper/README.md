# Building the paper

`paper.py` writes `paper-zh.html` and `paper-en.html`; its table is computed
from `../intro/charts/bench.csv`. The fonts are the npm packages
`@fontsource/noto-serif-sc` and `@fontsource/stix-two-text`. All paths must be
absolute:

```bash
python3 paper.py /path/to/docs/intro/charts /path/to/output /path/to/node_modules/@fontsource
```

Print the pages to PDF with Chromium, A4, with background graphics.
