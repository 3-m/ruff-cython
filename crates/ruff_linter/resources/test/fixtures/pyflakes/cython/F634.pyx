# F634: if-tuple
# Test in Python def
x, y = 1, 2
if (x, y):  # F634
    pass

# Test inside cdef function
cdef void test_cdef():
    a, b = 3, 4
    if (a, b):  # F634
        pass

# Test inside cpdef function
cpdef test_cpdef():
    c, d = 5, 6
    if (c, d):  # F634
        pass

# Test inside cdef class method
cdef class TestClass:
    def method(self):
        e, f = 7, 8
        if (e, f):  # F634
            pass

# Baseline Python case: if statement with logical operation
if x and y:
    pass

# Negative case: if statement with single variable
if x:
    pass
