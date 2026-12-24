# What Real can do beyond Blender. The steps are the same as in the build tool and run after the script.
import _real
_steps = []
def _plain(v):
    if hasattr(v, 'location') and hasattr(v, 'name'): return v.name
    if isinstance(v, (str, int, float, bool)) or v is None: return v
    if isinstance(v, dict): return {k: _plain(x) for k, x in v.items()}
    return [_plain(x) for x in v]
def step(op, **k): _steps.append({'op': op, **{a: _plain(b) for a, b in k.items()}})
def proportions(thing):
    """Real measurements in meters of a car, person, animal, chair or house."""
    return _real.call('proportions', str(thing))
def __getattr__(n):
    if n.startswith('__'): raise AttributeError(n)
    def f(object=None, **k): step(n, **({'object': object} if object is not None else {}), **k)
    return f
