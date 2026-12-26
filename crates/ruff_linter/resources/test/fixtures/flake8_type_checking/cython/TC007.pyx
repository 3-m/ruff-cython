# TC007: unquoted-type-alias

from typing import TYPE_CHECKING, TypeAlias

# Unquoted type alias referencing TYPE_CHECKING-only symbol (should fire)
if TYPE_CHECKING:
    from foo import Foo

OptFoo: TypeAlias = Foo | None  # TC007

# Python negative case: TYPE_CHECKING-safe or quoted
if TYPE_CHECKING:
    from bar import Bar

SafeType: TypeAlias = "Bar | None"

# In a cdef function
cdef void test_cdef():
    if TYPE_CHECKING:
        from typing import Dict
    MyType: TypeAlias = Dict | None  # TC007

# In a cpdef function
cpdef void test_cpdef():
    if TYPE_CHECKING:
        from typing import List
    MyType: TypeAlias = List | None  # TC007

# In a cdef class - type alias at class body
cdef class TypeContainer:
    if TYPE_CHECKING:
        from baz import Baz
    
    # Type alias in class body (Python can reference it)
    MyType: TypeAlias = Baz | int  # TC007
