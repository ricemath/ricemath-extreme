# pyrmathextreme

Extreme value statistics for Python: GEV and GPD distributions, fits by probability-weighted
moments and maximum likelihood, L-moments, return levels and their variances. The numbers come
from the Rust crate `ricemath-extreme` through its C library, which this platform wheel contains.
The package uses only the Python standard library (`ctypes`) at runtime.

```sh
pip install pyrmathextreme
```

```python
import pyrmathextreme as rx
```

See `docs/python.md` of the repository for the API.
