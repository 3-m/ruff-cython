# N803: Invalid argument name (should use snake_case)

# Python case: CamelCase argument (should fire)
def function(MyArg):  # N803
    pass

# Python case inside cdef function (should fire)
cdef void outer():
    def inner(BadParam):  # N803
        pass

# cdef function with invalid argument (should fire)
cdef void cdef_func(InvalidName):  # N803
    pass

# cpdef function with invalid argument (should fire)
cpdef str cpdef_func(CamelCaseArg):  # N803
    return str(CamelCaseArg)

# Python case: correct snake_case (should not fire)
def correct_function(my_arg):
    pass

# Negative case: even leading underscores must be lowercase
def func_with_private(_private_arg):
    pass

# cdef function with correct arguments (should not fire)
cdef void good_cdef_func(arg1, arg2):
    pass

# cpdef function with correct arguments (should not fire)
cpdef int another_good_func(param_one, param_two):
    return param_one + param_two

# cdef class method with invalid argument (in def method, also reported)
cdef class TestClass:
    def method(self, BadParam):  # N803
        pass

    cdef int cdef_method(self, int BadParam):  # N803
        return 0

    cdef int good_cdef_method(self, int good_param):
        return 0

# Typed C parameters are checked too
cdef int typed_params(int BadTyped, double good_typed):  # N803
    return 0
