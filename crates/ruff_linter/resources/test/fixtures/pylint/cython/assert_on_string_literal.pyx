# Test PLW0129: assert-on-string-literal

# Plain Python: assert on string literal (always True)
assert "string"  # PLW0129

# Cython cdef
cdef check_assert_cdef():
    assert "hello"  # PLW0129
    cdef int y = 5

# Cython cpdef
cpdef check_assert_cpdef():
    assert "world"  # PLW0129
    return True

# Cython cdef class
cdef class AssertChecker:
    def check(self):
        assert "test"  # PLW0129
        x = 1

# Negative: assert on variable
value = "string"
assert value
