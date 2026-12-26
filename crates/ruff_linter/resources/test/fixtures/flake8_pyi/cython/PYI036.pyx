# PYI036: bad-exit-annotation
from typing import Any

# Python baseline
class MyContext:
    def __enter__(self): ...
    def __exit__(self, x: int, y: int, z: int) -> None: ...  # PYI036

class BadContext:
    def __exit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> bool:  # PYI036
        return True

# Cdef function - reported (rule checks methods in classes inside functions)
cdef void cdef_func():
    class LocalContext:
        def __enter__(self): ...
        def __exit__(self, x: int, y: int, z: int) -> None: ...  # PYI036

    class LocalBadContext:
        def __exit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> bool:  # PYI036
            return True

# Cpdef function - not-applicable (closures inside cpdef functions not yet supported)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Cdef class - reported
cdef class CdefContext:
    def __enter__(self): ...
    def __exit__(self, x: int, y: int, z: int) -> None: ...  # PYI036

cdef class CdefBadContext:
    def __exit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> bool:  # PYI036
        return True
