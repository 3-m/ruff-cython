# Test: RUF031 - incorrectly-parenthesized-tuple-in-subscript
# Subscript expressions work in all function types

# Python baseline: should fire
x = [1, 2, 3, 4]
result = x[(1, 2)]  # RUF031

# OK: multiple items without parens
result_ok = x[1, 2]

# Negative case: parenthesized non-tuple
y = x[(0)]

# cdef function: subscript with parenthesized tuple
cdef void c_subscript():
    cdef object arr = [1, 2, 3, 4]
    cdef object res = arr[(1, 2)]  # RUF031

# cpdef function: subscript with parenthesized tuple
cpdef void cp_subscript():
    cdef object data = [10, 20, 30]
    cdef object r = data[(0, 1)]  # RUF031

# cdef class: subscript in method
cdef class SubscriptClass:
    def method_subscript(self):
        lst = [1, 2, 3, 4]
        result = lst[(1, 2)]  # RUF031
        
    def method_ok(self):
        lst = [1, 2, 3]
        result = lst[1, 2]  # OK
