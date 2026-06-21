# Advanced Python Type System

Python's typing module has evolved significantly. To be a Python Pro, you must leverage the type system to enforce constraints at analysis time rather than runtime.

## 1. Modern Syntax (Python 3.10+)
- **Union Types:** Use `|` instead of `Union`. Example: `def process(data: str | int) -> list[str]:`
- **Optional Types:** Use `X | None` instead of `Optional[X]`. Example: `user_id: int | None = None`
- **Built-in Generics:** Use `list[int]`, `dict[str, Any]` instead of `List[int]`, `Dict[str, Any]` from the `typing` module.

## 2. Protocols (Duck Typing)
Instead of inheriting from abstract base classes (ABC), use `typing.Protocol` to define structural subtyping.
```python
from typing import Protocol

class Drivable(Protocol):
    def drive(self, speed: int) -> None: ...

def start_trip(vehicle: Drivable) -> None:
    vehicle.drive(50)
```
This decouples the interface from the implementation. Any class with a matching `drive` method satisfies the type checker without needing to subclass `Drivable`.

## 3. Type Aliases and NewType
- **TypeAlias** (Python 3.10+): `UserId: TypeAlias = int`
- **NewType:** Use when you want the type checker to treat a primitive as a distinct type to prevent accidental mixing (e.g., mixing a `UserId` with a `ProductId`).
```python
from typing import NewType
UserId = NewType('UserId', int)
def get_user(id: UserId) -> str: ...
```

## 4. Generics and TypeVars
When a function's return type depends on its arguments, use generics.
```python
from typing import TypeVar, Sequence

T = TypeVar('T')

def get_first(items: Sequence[T]) -> T | None:
    return items[0] if items else None
```

## 5. Mypy Strict Mode
Always strive to pass `mypy --strict`. This requires:
- `--disallow-untyped-defs`
- `--check-untyped-defs`
- `--warn-return-any`
- `--no-implicit-optional`