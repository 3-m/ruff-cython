# FURB140: reimplemented-starmap

def zipped():
    return zip([(1, 2), (3, 4)])

def comprehension_demo():
    # Python case: comprehension with zip
    result = [print(x, y) for x, y in zipped()]  # FURB140
    return result

# Cython cdef case
cdef comprehension_cdef():
    tuples = [(1, 2), (3, 4)]
    result = [print(x, y) for x, y in tuples]  # FURB140
    return result

# Cython cpdef case
cpdef comprehension_cython():
    # Cython case: same pattern
    tuples = [(1, 2), (3, 4)]
    result = [print(x, y) for x, y in tuples]  # FURB140
    return result

# Cython cdef class case
cdef class StarMapHandler:
    def process(self):
        tuples = [(1, 2), (3, 4)]
        result = [print(x, y) for x, y in tuples]  # FURB140
        return result

def counted_comprehension(n):
    return [print(*args) for args from 0 <= args < n]  # no diagnostic
