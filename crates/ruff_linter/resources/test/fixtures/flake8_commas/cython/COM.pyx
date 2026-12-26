# Python baseline cases
# Good case
def py_good_list():
    values = [
        1,
        2,
    ]

# Bad case
def py_bad_list():
    values = [
        1,
        2  # COM812
    ]

# Negative case - should not be reported
py_single_line = [1, 2, 3]

# cdef function with multiline parameters
cdef int cdef_func(
    int a,
    int b  # COM812
):
    return a + b

# cdef function with good trailing comma
cdef int cdef_good(
    int x,
    int y,
):
    return x + y

# cpdef function with missing trailing comma
cpdef int cpdef_func(
    int a,
    int b  # COM812
):
    return a + b

# cpdef function with good trailing comma
cpdef int cpdef_good(
    int x,
    int y,
):
    return x + y

# cdef class with methods
cdef class MyClass:
    # cdef method with missing trailing comma
    cdef int cdef_method(
        self,
        int a,
        int b  # COM812
    ):
        return a + b

    # cdef method with good trailing comma
    cdef int cdef_good_method(
        self,
        int x,
        int y,
    ):
        return x + y

    # cpdef method with missing trailing comma
    cpdef int cpdef_method(
        self,
        int a,
        int b  # COM812
    ):
        return a + b

    # cpdef method with good trailing comma
    cpdef int cpdef_good_method(
        self,
        int x,
        int y,
    ):
        return x + y

    # def method in cdef class with missing trailing comma
    def def_method(
        self,
        a,
        b  # COM812
    ):
        return a + b

    # def method in cdef class with good trailing comma
    def def_good_method(
        self,
        x,
        y,
    ):
        return x + y

# cdef with bad list
cdef_list = [
    1,
    2  # COM812
]

# cdef with good dict
cdef_dict = {
    "a": 1,
    "b": 2,
}

# Bare tuple (negative case - should not report for cdef)
bare = int(),
