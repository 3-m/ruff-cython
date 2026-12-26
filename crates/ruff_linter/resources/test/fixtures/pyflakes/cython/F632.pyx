# F632: is-literal
# Test in Python def
x = "abc"
if x is "abc":  # F632
    pass

# Test inside cdef function
cdef void test_cdef():
    y = "xyz"
    if y is "xyz":  # F632
        pass

# Test inside cpdef function
cpdef test_cpdef():
    z = "def"
    if z is "def":  # F632
        pass

# Test inside cdef class method
cdef class TestClass:
    def method(self):
        w = "ghi"
        if w is "ghi":  # F632
            pass

# Baseline Python case: using == for literal comparison
if x == "abc":
    pass

# Negative case: using 'is' for non-literal comparison
if x is None:
    pass
