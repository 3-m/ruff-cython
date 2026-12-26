from typing import cast

# TC006: runtime-cast-value
x = cast(int, "5")  # TC006
y = cast(str, 42)  # TC006

# Negative case: cast with string type (OK)
z = cast("int", "5")

# Cython context: cdef function
cdef test_cast():
    from typing import cast
    cdef object val = cast(int, "5")  # TC006
    cdef object val2 = cast(str, 42.0)  # TC006
    return val

# Cython cpdef
cpdef cpdef_cast():
    from typing import cast
    cdef object val = cast(int, "5")  # TC006
    return val

# Cython cdef class
cdef class CastTest:
    def method(self):
        from typing import cast
        x = cast(int, "5")  # TC006
        return x

# OK: no flag needed - cast with type variable or complex type
from typing import TypeVar, List
T = TypeVar("T")
def ok_cast(obj) -> int:
    # This is OK
    return cast(int, obj)  # TC006
