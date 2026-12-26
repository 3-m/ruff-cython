# assert-used in various contexts

# Python baseline
def py_fn():
    assert True  # S101

# cdef function
cdef void c_fn():
    assert True  # S101

# cpdef function
cpdef void cp_fn():
    assert True  # S101

# cdef class with method
cdef class MyClass:
    def method(self):
        assert True  # S101

# Negative
def ok_fn():
    x = 1
