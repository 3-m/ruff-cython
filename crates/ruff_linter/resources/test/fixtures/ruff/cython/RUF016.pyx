# RUF016: invalid-index-type

# Python context: should trigger (invalid index types)
var = "abc"["x"]  # RUF016
var = [1, 2, 3]["x"]  # RUF016
var = [1, 2, 3][0.25]  # RUF016

# Python def function with literals - should trigger
def python_func():
    val = "hello"["x"]  # RUF016
    return val

# cdef function with literals - should trigger
cdef str cdef_index():
    val = "hello"["x"]  # RUF016
    return val

# cpdef function with literals - should trigger
cpdef str cpdef_index():
    val = "hello"["x"]  # RUF016
    return val

# cdef class method - should trigger
cdef class MyClass:
    def method(self):
        val = "hello"["x"]  # RUF016
        return val

# Module-level cases that should trigger (using literals for type inference)
module_result = "test"["x"]  # RUF016
module_result2 = [1, 2, 3]["x"]  # RUF016

# No diagnostic: valid integer and slice indices
valid1 = "abc"[0]
valid2 = [1, 2, 3][0:2]
valid3 = (1, 2, 3)[1]
