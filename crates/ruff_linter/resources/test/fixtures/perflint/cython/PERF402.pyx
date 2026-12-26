# PERF402 - manual-list-copy

# Python baseline: bad
def f():
    items = [1, 2, 3, 4]
    result = []
    for i in items:
        result.append(i)  # PERF402

# Python baseline: good
def f_good():
    items = [1, 2, 3, 4]
    result = items.copy()  # silent

# cdef
cdef void cdef_manual_copy():
    cdef list items = [1, 2, 3, 4]
    cdef list result = []
    cdef int i
    for i in items:
        result.append(i)  # PERF402

# cpdef
cpdef void cpdef_manual_copy():
    cdef list items = [1, 2, 3, 4]
    cdef list result = []
    cdef int i
    for i in items:
        result.append(i)  # PERF402

# cdef class
cdef class ListCopier:
    def py_method(self):
        items = [1, 2, 3, 4]
        result = []
        for i in items:
            result.append(i)  # PERF402
    
    cdef void c_method(self):
        cdef list items = [1, 2, 3, 4]
        cdef list result = []
        cdef int i
        for i in items:
            result.append(i)  # PERF402
