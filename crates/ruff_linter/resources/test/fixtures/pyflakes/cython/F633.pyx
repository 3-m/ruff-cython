# F633: invalid-print-syntax
# from __future__ import print_function makes print a function
# In pure Python mode (when print_function is imported), F633 detects >> used with the print function

from __future__ import print_function
import sys

# Baseline Python case: Python 2 print syntax with future import
x = print >> sys.stderr  # F633

# Negative case: normal print function call
print("hello", file=sys.stderr)

# cdef function case: Python 2 print syntax
cdef void test_cdef():
    y = print >> sys.stderr  # F633

# cpdef function case: Python 2 print syntax
cpdef void test_cpdef():
    z = print >> sys.stderr  # F633

# cdef class case: Python 2 print syntax
cdef class MyClass:
    def test_method(self):
        w = print >> sys.stderr  # F633
