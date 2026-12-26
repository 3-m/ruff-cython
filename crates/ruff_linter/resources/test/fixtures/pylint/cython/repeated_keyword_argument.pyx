# Cython construct tests
cdef void test_cdef():
    result = func(1, 2, c=3, **{"c": 4})  # PLE1132

cpdef void test_cpdef():
    result = func(1, 2, c=3, **{"c": 4})  # PLE1132

cdef class TestClass:
    def method(self):
        result = func(1, 2, c=3, **{"c": 4})  # PLE1132

def func(a, b, c):
    return a + b + c

# Test PLE1132: repeated-keyword-argument

# Repeated keyword argument - Wrong
result = func(1, 2, c=3, **{"c": 4})  # PLE1132

# Valid call - Correct
result2 = func(1, 2, c=3)
result3 = func(1, 2, **{"c": 3})
