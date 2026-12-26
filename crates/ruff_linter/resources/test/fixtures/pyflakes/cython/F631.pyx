# F631: assert-tuple
# Test case: assert with tuple (likely a mistake) - Python def
x = 1
assert (x, "message")  # F631

# Test inside cdef function
cdef void test_cdef():
    y = 2
    assert (y, "message")  # F631

# Test inside cpdef function
cpdef test_cpdef():
    z = 3
    assert (z, "message")  # F631

# Test inside cdef class method
cdef class TestClass:
    def method(self):
        w = 4
        assert (w, "message")  # F631

# Baseline Python case: assert with expression and message
assert x, "message"

# Negative case: assert with single value
assert x
