# RUF007: zip-instead-of-pairwise

# Python context: should trigger
letters = "ABCD"
list(zip(letters, letters[1:]))  # RUF007

# Cython context with Python-level objects
def python_pairwise():
    x = [1, 2, 3, 4]
    # Should trigger
    result = list(zip(x, x[1:]))  # RUF007
    return result

# cdef function with pairwise pattern
cdef list cdef_pairwise():
    cdef list items = [1, 2, 3, 4]
    # Should trigger: zip on Python lists
    return list(zip(items, items[1:]))  # RUF007

# cpdef function with pairwise pattern
cpdef list cpdef_pairwise(list data):
    # Should trigger: zip on Python lists
    return list(zip(data, data[1:]))  # RUF007

# cdef class with method using pairwise pattern
cdef class PairwiseProcessor:
    def process(self, list items):
        # Should trigger: zip on Python lists
        return list(zip(items, items[1:]))  # RUF007

# No diagnostic: different inputs
input1 = [1, 2, 3]
input2 = [2, 3, 4]
zip(input1, input2)

# No diagnostic: non-successive
y = [1, 2, 3, 4]
zip(y, y[2:])
