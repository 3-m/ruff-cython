# FURB113: repeated-append

# Python case
def append_demo():
    nums = []
    nums.append(1)  # FURB113
    nums.append(2)

# Cython cdef case
cdef append_cdef():
    cdef list items = []
    items.append(1)  # FURB113
    items.append(2)
    return items

# Cython cpdef case
cpdef append_twice():
    items = []
    items.append(1)  # FURB113
    items.append(2)
    return items

# Cython cdef class case
cdef class AppendHelper:
    def append_items(self):
        items = []
        items.append(1)  # FURB113
        items.append(2)
        return items
