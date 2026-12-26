# UP030: format-literals
# {0} {1} format should use {} instead

# Python baseline: should fire
x = "{0} {1}".format(1, 2)  # UP030

# Python baseline: should NOT fire
y = "{} {}".format(1, 2)

# cdef function: should fire
cdef void check_cdef():
    z = "{0}".format(42)  # UP030

# cpdef function: should fire
cpdef void check_cpdef():
    w = "{0} {1} {2}".format(1, 2, 3)  # UP030

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef void method_cdef(self):
        s = "{0}".format(42)  # UP030
    
    # cpdef method: should fire
    cpdef void method_cpdef(self):
        t = "{0} {1}".format(1, 2)  # UP030
    
    # def method: should fire
    def method_def(self):
        u = "{0}".format(99)  # UP030

# Negative case: modern format
def negative_case():
    return "{} {}".format(1, 2)
