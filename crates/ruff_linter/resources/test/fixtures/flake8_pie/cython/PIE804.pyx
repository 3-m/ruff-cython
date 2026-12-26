# Python baseline: unnecessary dict kwargs
def foo(bar):
    return bar + 1

print(foo(**{"bar": 2}))  # PIE804

# cdef function: calling Python function with dict kwargs
def py_func(x, y):
    return x + y

cdef call_with_dict():
    result = py_func(**{"x": 1, "y": 2})  # PIE804
    return result

# cpdef function with dict kwargs
cpdef int call_with_dict_cpdef():
    result = py_func(**{"x": 1, "y": 2})  # PIE804
    return result

# cdef class with method using dict kwargs
cdef class CythonClass:
    def method_with_dict_kwargs(self):
        result = py_func(**{"x": 1, "y": 2})  # PIE804
        return result

# Negative: dynamic dict that cannot be unpacked statically
cdef dict dynamic = {"param": 5}
print(foo(**dynamic))

