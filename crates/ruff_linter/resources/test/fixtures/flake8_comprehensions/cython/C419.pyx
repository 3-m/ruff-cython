# C419: unnecessary comprehension in call
# not-applicable(cpdef): C419 always rewrites the list comprehension to a generator expression, which Cython rejects in cpdef functions.

# Python baseline
x = [1, 2, 3]
result1 = any([i for i in x])  # C419
result2 = all([i for i in x])  # C419

# cdef function
cdef void cdef_c419():
    cdef list x = [1, 2, 3]
    result1 = any([i for i in x])  # C419
    result2 = all([i for i in x])  # C419

# cpdef function
cpdef void cpdef_c419():
    x = [1, 2, 3]
    result = any([i for i in x])  # no diagnostic

cdef void nogil_c419() nogil:
    x = [1, 2, 3]
    result = any([i for i in x])  # no diagnostic

# cdef class
cdef class C419Class:
    def py_method(self):
        x = [1, 2, 3]
        return any([i for i in x])  # C419

    cdef cdef_method(self):
        x = [1, 2, 3]
        return all([i for i in x])  # C419

    cpdef cpdef_method(self):
        x = [1, 2, 3]
        return any([i for i in x])  # no diagnostic

# Negative case - should not report
result3 = any(i for i in x)
result4 = all(i for i in x)
