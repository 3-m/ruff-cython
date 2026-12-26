# PERF101 - unnecessary-list-cast
# Should fire on list() cast in for loop

# Python baseline
items = (1, 2, 3)
for i in list(items):  # PERF101
    pass

# Negative case - good
items = [1, 2, 3]
for i in items:
    pass

# cdef function
cdef void cdef_list_cast():
    cdef int i
    items = (1, 2, 3)
    for i in list(items):  # PERF101
        pass

# cpdef function
cpdef void cpdef_list_cast():
    cdef int i
    items = (1, 2, 3)
    for i in list(items):  # PERF101
        pass

# cdef class
cdef class ListCaster:
    def py_method(self):
        items = (1, 2, 3)
        for i in list(items):  # PERF101
            pass
    
    cdef void c_method(self):
        cdef int i
        items = (1, 2, 3)
        for i in list(items):  # PERF101
            pass

