# B002: Unary prefix increment/decrement (++/-- operators)

# Python baseline - should report
x = 5
y = ++x  # B002
z = --x  # B002

# Negative cases - should not report
a = +x  # single unary plus
b = -x  # single unary minus
c = x + 1  # addition
d = x - 1  # subtraction

# cdef function context
cdef void test_unary():
    cdef int n = 5
    cdef int result1 = ++n  # B002
    cdef int result2 = --n  # B002

# cpdef function context
cpdef int cpdef_unary():
    cdef int n = 5
    return ++n  # B002

# cdef class context
cdef class UnaryTestClass:
    cdef int value
    
    def __init__(self):
        self.value = 10
    
    cdef int increment(self):
        return ++self.value  # B002
    
    def decrement(self):
        return --self.value  # B002
