# Python function with unused argument - should trigger
def f(x):  # ARG001
    print("Hello, world!")

# Python function with used argument - should not trigger
def g(x):
    print(x)

# Cdef function with unused argument
cdef void cdef_func(int x):  # ARG001
    print("Hello from C")

# Cpdef function with unused argument
cpdef void cpdef_func(int x):  # ARG001
    print("Hello from cpdef")

# Stub bodies should not trigger unused-argument diagnostics.
cpdef void on_event(int code):
    pass  # no diagnostic

cdef int compute(int x) except -1:
    raise NotImplementedError  # no diagnostic

# Cdef class: an unused method argument is ARG002, but a function nested in a method is a plain
# function
cdef class MyClass:
    def method(self, x):
        def inner(y):  # ARG001
            print("Hello from inner")
        inner(x)
    
    cdef void c_method(self, int x):
        print("Hello from c_method")

# Lambda with unused argument (not a function definition)
my_lambda = lambda x: print("Hello")


# Legacy property accessors receive the instance even if their bodies do not use it.
cdef class LegacyProperties:
    property value:
        def __get__(self):  # no diagnostic
            return 1

        def __set__(self, value):  # no diagnostic: method arguments belong to ARG002
            print("setting")

        def __del__(self):  # no diagnostic
            print("deleting")

    property nested:
        def __get__(self):  # no diagnostic
            def inner(unused):  # ARG001
                print("inner")
            return inner
