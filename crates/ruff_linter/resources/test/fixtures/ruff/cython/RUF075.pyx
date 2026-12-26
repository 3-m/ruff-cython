from contextlib import contextmanager

# Python baseline - unprotected context manager
@contextmanager
def my_context():
    print("setup")
    yield  # RUF075
    print("cleanup")

# Correct: protected context manager
@contextmanager
def protected_context():
    print("setup")
    try:
        yield
    finally:
        print("cleanup")

# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cpdef): cython error "'yield' not supported here"

# Cdef class with def methods - def methods can have @contextmanager decorator
cdef class C:
    # Unprotected yield in context manager method
    @contextmanager
    def my_method(self):
        print("setup")
        yield  # RUF075
        print("cleanup")
    
    # Protected yield
    @contextmanager
    def protected_method(self):
        print("setup")
        try:
            yield
        finally:
            print("cleanup")
