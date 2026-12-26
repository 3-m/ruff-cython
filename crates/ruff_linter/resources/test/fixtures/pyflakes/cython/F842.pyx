# F842: unused-annotation
# Test case: annotation without assignment - Python def
def f():
    x: int  # F842

# Test inside cdef function
cdef void test_cdef():
    y: int  # F842

# Test inside cpdef function
cpdef test_cpdef():
    z: int  # F842

# Test inside cdef class method
cdef class TestClass:
    def method(self):
        w: int  # F842

# Baseline Python case: annotation with assignment
def g():
    a: int = 1
    return a

# Negative case: annotation of existing variable
def h():
    b = 1
    b: int
    return b
