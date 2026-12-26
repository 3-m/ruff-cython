# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for invalid assignments to `__all__`"
# Test PLE0605: invalid-all-format

# Valid module-level __all__
__all__ = ["foo", "bar"]
__all__ = ("foo", "bar")

# Invalid module-level __all__ format - not a list or tuple
__all__ = "foo"  # PLE0605

__all__ = {"foo": 1}  # PLE0605

__all__ = {"foo", "bar"}  # PLE0605

# Cython: cdef function with __all__ - rule doesn't check local scopes
cdef void test_cdef():
    __all__ = "invalid"

# Cython: cpdef function with __all__ - rule doesn't check local scopes
cpdef object test_cpdef():
    __all__ = {"invalid"}
    return None

# Cython: cdef class with __all__ in method - rule doesn't check local scopes
cdef class TestClass:
    def method(self):
        __all__ = {"key": "value"}
