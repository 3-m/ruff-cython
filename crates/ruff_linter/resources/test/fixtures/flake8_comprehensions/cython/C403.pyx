# C403: unnecessary list comprehension for set

# Python baseline
items = [1, 2, 3]
result = set([x for x in items])  # C403

# cdef function
cdef void cdef_c403():
    cdef list items = [1, 2, 3]
    result = set([x for x in items])  # C403

# cpdef function
cpdef void cpdef_c403():
    items = [1, 2, 3]
    result = set([x for x in items])  # C403

# cdef class
cdef class C403Class:
    def py_method(self):
        items = [1, 2, 3]
        return set([x for x in items])  # C403
    
    cdef cdef_method(self):
        items = [1, 2, 3]
        return set([x for x in items])  # C403
    
    cpdef cpdef_method(self):
        items = [1, 2, 3]
        return set([x for x in items])  # C403

# Negative case - should not report
result2 = set(x for x in items)
