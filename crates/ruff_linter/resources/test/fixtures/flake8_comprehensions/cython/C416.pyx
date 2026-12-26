# C416: unnecessary comprehension

# Python baseline
x = [1, 2, 3]
result1 = [i for i in x]  # C416
result2 = {i for i in x}  # C416

# cdef function
cdef void cdef_c416():
    cdef list x = [1, 2, 3]
    result1 = [i for i in x]  # C416
    result2 = {i for i in x}  # C416

# cpdef function
cpdef void cpdef_c416():
    x = [1, 2, 3]
    result = [i for i in x]  # C416

# cdef class
cdef class C416Class:
    def py_method(self):
        x = [1, 2, 3]
        return [i for i in x]  # C416
    
    cdef cdef_method(self):
        x = [1, 2, 3]
        return {i for i in x}  # C416
    
    cpdef cpdef_method(self):
        x = [1, 2, 3]
        return [i for i in x]  # C416

# Negative case - should not report
result3 = [i*2 for i in x]

# Counted comprehensions are not equivalent to their loop bounds.
def counted_comprehensions(n):
    [i for i from 0 <= i < n]  # no diagnostic
    {i for i from 0 <= i < n}  # no diagnostic
    {i: i for i from 0 <= i < n}  # no diagnostic
