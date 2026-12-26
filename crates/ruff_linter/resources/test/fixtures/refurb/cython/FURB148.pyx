# FURB148: unnecessary-enumerate

def iteration_demo():
    # Python case
    items = [1, 2, 3]
    for i, x in enumerate(items):  # FURB148
        total = i  # only i used, not x

def enumerate_with_index():
    data = ["a", "b", "c"]
    for idx, val in enumerate(data):  # FURB148
        result = idx  # if only idx used, should flag
    return result

# Cython cdef case
cdef enumerate_cdef():
    arr = [10, 20, 30]
    for i, val in enumerate(arr):  # FURB148
        total = i  # only i used, not val
    return total

# Cython cpdef case
cpdef enumerate_cython():
    # Cython case
    arr = [10, 20, 30]
    for i, val in enumerate(arr):  # FURB148
        total = i  # only i used, not val
    return total

# Cython cdef class case
cdef class Enumerator:
    def process(self):
        items = [1, 2, 3]
        result = 0
        for i, x in enumerate(items):  # FURB148
            result = i  # only i used, not x
        return result
