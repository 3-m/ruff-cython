# SIM117: multiple-with-statements

class A:
    def __enter__(self):
        return self
    def __exit__(self, *args):
        pass

class B:
    def __enter__(self):
        return self
    def __exit__(self, *args):
        pass

# Python case - should trigger
def test1():
    with A():  # SIM117
        with B():
            pass

# Python case - correct usage - should not trigger
def test2():
    with A(), B():
        pass

# Cython function - should trigger
def with_statements():
    with A():  # SIM117
        with B():
            pass

# Cython cdef function - should trigger
cdef with_statements_cdef():
    with A():  # SIM117
        with B():
            pass

# Cython cpdef function - should trigger
cpdef with_statements_cpdef():
    with A():  # SIM117
        with B():
            pass

# Cython cdef class - should trigger
cdef class WithHandler:
    def handle(self):
        with A():  # SIM117
            with B():
                pass
    
    cdef handle_cdef(self):
        with A():  # SIM117
            with B():
                pass
