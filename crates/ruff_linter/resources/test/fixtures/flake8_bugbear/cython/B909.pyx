# Python case - should fire
items = [1, 2, 3]
for item in items:
    items.append(item)  # B909

# Cython case with C list and Python loop
cdef void loop_mutation():
    cdef list items = [1, 2, 3]
    for item in items:
        items.append(item)  # B909

# Cython case - mutating in cdef function
cdef void cdef_loop():
    items = [1, 2, 3]
    for item in items:
        items.remove(0)  # B909

# Cython cpdef function
cpdef void cpdef_loop():
    items = [1, 2, 3]
    for item in items:
        items.pop()  # B909

# Cython cdef class
cdef class LoopMutator:
    def mutate_loop(self):
        items = [1, 2, 3]
        for item in items:
            items.append(item)  # B909

# Cython with C integer but Python list
cdef void c_int_python_list():
    cdef int idx
    items = [1, 2, 3]
    for idx in range(len(items)):
        items.pop()  # OK (iteration is over range, not items)
