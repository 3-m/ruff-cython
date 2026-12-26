# PERF401 - manual-list-comprehension

# Python baseline: bad
def f():
    items = [1, 2, 3, 4]
    result = []
    for i in items:
        if i % 2:
            result.append(i)  # PERF401

# Python baseline: good
def f_good():
    items = [1, 2, 3, 4]
    result = [i for i in items if i % 2]  # silent

# cdef - simple without condition
cdef void cdef_manual_list():
    cdef list items = [1, 2, 3, 4]
    cdef list result = []
    cdef int i
    for i in items:
        result.append(i)

# cpdef - with condition like Python
cpdef void cpdef_manual_list():
    cdef int i
    items = [1, 2, 3, 4]
    result = []
    for i in items:
        if i % 2:
            result.append(i)  # PERF401

# cdef class
cdef class ListBuilder:
    def py_method(self):
        items = [1, 2, 3, 4]
        result = []
        for i in items:
            result.append(i * 2)  # PERF401
    
    cdef void c_method(self):
        cdef list items = [1, 2, 3, 4]
        cdef list result = []
        cdef int i
        for i in items:
            result.append(i * 2)  # PERF401
