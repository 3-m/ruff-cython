# UP036: outdated-version-block
# sys.version_info checks for very old Python versions should be removed

import sys

# Python baseline: should fire for very old Python version check
if sys.version_info < (3, 0):  # UP036
    x = 1
else:
    x = 2

# Python baseline: should NOT fire for reasonable version checks
if sys.version_info >= (3, 8):  # UP036
    y = 3
else:
    y = 4

# cdef function: should fire
cdef void check_cdef():
    if sys.version_info < (3, 5):  # UP036
        z = 5
    else:
        z = 6

# cpdef function: should fire
cpdef void check_cpdef():
    if sys.version_info < (3, 6):  # UP036
        w = 7
    else:
        w = 8

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef void method_cdef(self):
        if sys.version_info < (3, 4):  # UP036
            s = 9
        else:
            s = 10
    
    # cpdef method: should fire
    cpdef void method_cpdef(self):
        if sys.version_info < (3, 3):  # UP036
            t = 11
        else:
            t = 12
    
    # def method: should fire
    def method_def(self):
        if sys.version_info < (3, 2):  # UP036
            u = 13
        else:
            u = 14

# Negative case: reasonable version check
def negative_case():
    if sys.version_info >= (3, 9):  # UP036
        return 99
    else:
        return 0
