# B912: map without explicit strict
# Python case
result = map(lambda x: x * 2, [1, 2, 3], [4, 5, 6])  # B912

# Cython context
cdef void test_b912_cdef():
    # Should fire: map with 2+ iterables, no strict
    result1 = map(lambda x: x * 2, [1, 2, 3], [4, 5, 6])  # B912
    
    # Should not fire: only 1 iterable
    result2 = map(lambda x: x * 2, [1, 2, 3])
    
    # Should not fire: has explicit strict
    result3 = map(lambda x: x * 2, [1, 2, 3], [4, 5, 6], strict=True)

# cpdef: map with named function instead of lambda (no closure)
def transform_func(x):
    return str(x).upper()

cpdef void test_b912_cpdef():
    # Should fire: map with 2+ iterables, no strict
    result1 = map(transform_func, [1, 2, 3], [4, 5, 6])  # B912
    
cdef class MyClass:
    def transform(self):
        # Should fire
        return map(str.upper, ["a", "b"], ["c", "d"])  # B912
