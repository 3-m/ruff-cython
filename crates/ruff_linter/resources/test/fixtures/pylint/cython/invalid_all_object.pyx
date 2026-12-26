# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for the inclusion of invalid objects in `__all__`"
# Test PLE0604: invalid-all-object

# Valid module-level __all__
__all__ = ["foo", "bar"]

# Invalid module-level __all__ with non-string objects
__all__ = [1, 2, 3]  # PLE0604

__all__ = ["foo", None, "bar"]  # PLE0604

class MyClass:
    pass

__all__ = [MyClass, "foo"]  # PLE0604

# Cython: cdef function with __all__ - rule doesn't check local scopes
cdef void test_cdef():
    __all__ = [1, 2, 3]

# Cython: cpdef function with __all__ - rule doesn't check local scopes
cpdef object test_cpdef():
    __all__ = [1, 2, 3]
    return None

# Cython: cdef class with __all__ in method - rule doesn't check local scopes
cdef class TestClass:
    def method(self):
        __all__ = [1, 2, 3]
