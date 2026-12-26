# RUF017: quadratic-list-summation

# Python context: should trigger
x = [1, 2, 3]
y = [4, 5, 6]
sum([x, y], [])  # RUF017
sum([x, y], start=[])  # RUF017

# Python def function
def python_lists():
    a = [1, 2]
    b = [3, 4]
    result = sum([a, b], [])  # RUF017
    return result

# cdef function
cdef list cdef_sum():
    a = [1, 2]
    b = [3, 4]
    result = sum([a, b], [])  # RUF017
    return result

# cpdef function
cpdef list cpdef_sum():
    a = [1, 2]
    b = [3, 4]
    result = sum([a, b], [])  # RUF017
    return result

# cdef class method
cdef class MyClass:
    def method(self):
        a = [1, 2]
        b = [3, 4]
        result = sum([a, b], [])  # RUF017
        return result

# No diagnostic: sum() without list start
sum([x, y])  # OK
sum([[1, 2, 3], [4, 5, 6]])  # OK

# No diagnostic: sum() with non-list start
sum([x, y], start=())  # OK (tuple, not list)
sum([x, y], start={})  # OK (dict, not list)
