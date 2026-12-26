# PLE4703: modified-iterating-set
# Modified iterating set (should fire)
s = {1, 2, 3, 4}
for item in s:  # PLE4703
    if item > 2:
        s.remove(item)  # should fire

# Cython: cdef function
cdef void cdef_func():
    data = {1, 2, 3}
    for item in data:  # PLE4703
        if item == 1:
            data.discard(item)  # should fire

# Cython: cdef class - iterating and modifying a local set
cdef class MyClass:
    cdef set data
    def modify_during_iter(self):
        data_copy = {1, 2, 3}
        for item in data_copy:  # PLE4703
            if item < 2:
                data_copy.remove(item)  # should fire

# Cython: cpdef function
cpdef void cpdef_modify_set(set s):
    for item in s:  # PLE4703
        if item == 1:
            s.remove(item)  # should fire
        
# OK: cpdef function with separate iteration and modification
cpdef void cpdef_safe_set(set s):
    items_to_remove = [item for item in s if item < 2]
    for item in items_to_remove:
        s.remove(item)  # should not fire - modifying after loop
