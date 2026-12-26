# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# PT008: pytest-patch-with-lambda
# Error: lambda in patch call

def dummy_patch():
    pass

def dummy_object():
    pass

def dummy_attr():
    pass

# Error: lambda in patch
mocker = None
mocker.patch("module.name", lambda: None)  # PT008

# OK: lambda with args
mocker.patch("module.name", lambda x: x)

# OK: lambda with multiple args
mocker.patch("module.name", lambda x, y: x)

# Error in Cython cdef function
cdef void cdef_with_patch():
    # Error: lambda with no args
    mocker = None
    mocker.patch("module.name", lambda: None)  # PT008

def py_func_with_patch():
    # Error: lambda with no args
    mocker = None
    mocker.patch("module.name", lambda: None)  # PT008
    
    # OK: not lambda
    mocker.patch("module.name", lambda x: x)

# Cython class can have methods that patch
cdef class CythonClass:
    def test_method(self):
        mocker = None
        # Error
        mocker.patch("module.name", lambda: None)  # PT008
        # OK
        mocker.patch.object(dummy_object, "attr", lambda x: x)
