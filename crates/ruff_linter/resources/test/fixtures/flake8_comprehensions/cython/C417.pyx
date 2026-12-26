# C417: unnecessary map
# not-applicable(cpdef): C417's direct-map rewrite creates a generator expression, which Cython rejects in cpdef functions.

# Python baseline
nums = [1, 2, 3]
result1 = map(lambda x: x + 1, nums)  # C417
result2 = list(map(lambda x: x * 2, nums))  # C417

# cdef function
cdef void cdef_c417():
    cdef list nums = [1, 2, 3]
    result1 = map(lambda x: x + 1, nums)  # C417
    result2 = list(map(lambda x: x * 2, nums))  # C417

# cpdef function: the generator-expression rewrite is not valid in a cpdef function
cpdef void cpdef_c417():
    nums = [1, 2, 3]
    result = map(lambda x: x + 1, nums)  # no diagnostic

# cdef class
cdef class C417Class:
    def py_method(self):
        nums = [1, 2, 3]
        return list(map(lambda x: x * 2, nums))  # C417

    cdef cdef_method(self):
        nums = [1, 2, 3]
        return list(map(lambda x: x + 1, nums))  # C417

    # cpdef method would require lambda - not applicable

# Negative case - should not report
result3 = [i + 1 for i in nums]
