from typing import TYPE_CHECKING

# Module-level TYPE_CHECKING block (positive case)
if TYPE_CHECKING:
    import foo  # TC004

def bar() -> None:
    foo.bar()

# Python negative case (no TYPE_CHECKING block)
def bar2():
    import foo
    foo.bar()

# Cdef function with TYPE_CHECKING block inside
cdef void cdef_with_typing():
    if TYPE_CHECKING:
        import foo  # TC004
    foo.bar()

# Cpdef function with TYPE_CHECKING block inside
cpdef void cpdef_with_typing():
    if TYPE_CHECKING:
        import foo  # TC004
    foo.bar()

# Cdef class method with TYPE_CHECKING block inside
cdef class TestClass:
    def method_with_typing(self):
        if TYPE_CHECKING:
            import foo  # TC004
        foo.bar()
