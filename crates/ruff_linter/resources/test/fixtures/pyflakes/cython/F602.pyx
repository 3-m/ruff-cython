# F602: multi-value-repeated-key-variable

a, b = 1, 2

# Python baseline
x = {a: 1, a: 2}  # F602

# cdef function
cdef cdef_f602():
    x = {a: 1, a: 2}  # F602

# cpdef function
cpdef cpdef_f602():
    x = {a: 1, a: 2}  # F602

# cdef class
cdef class F602Class:
    def py_method(self):
        x = {a: 1, a: 2}  # F602

    cdef cdef_method(self):
        x = {a: 1, a: 2}  # F602

    cpdef cpdef_method(self):
        x = {a: 1, a: 2}  # F602

# Negative case - should not report
y = {a: 1, b: 2}
