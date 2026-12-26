# F811: redefined-while-unused

# Baseline Python case: function defined once
def i():
    pass

# Negative case: function defined and used before redefining
def j():
    pass

j()

def j():
    pass

# Test case: function redefined before use at module level
def f():
    pass

def f():  # F811
    pass

# Test inside cdef function (redefinition inside cdef)
cdef void test_cdef():
    def g():
        pass
    def g():  # F811
        pass

# cpdef function - redefinition of local import (no closure needed)
cpdef void test_cpdef():
    from os import path
    from os import path  # F811

# Test inside cdef class
cdef class TestClass:
    def method_a(self):
        pass
    def method_a(self):  # F811
        pass
