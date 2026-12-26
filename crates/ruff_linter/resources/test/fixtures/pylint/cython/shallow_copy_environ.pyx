# PLW1507: shallow-copy-environ

import copy
import os

# Should fire: shallow copy of os.environ
env = copy.copy(os.environ)  # PLW1507

# Valid: using os.environ.copy()
env2 = os.environ.copy()

# Cython case: def function
def cython_env_ops():
    # Should fire: shallow copy in function
    import copy, os
    env = copy.copy(os.environ)  # PLW1507
    
    # Valid: correct method
    env2 = os.environ.copy()

# Cython case: cdef function
cdef void cython_cdef_env_ops():
    # Should fire: shallow copy in cdef function
    cdef object env
    env = copy.copy(os.environ)  # PLW1507

# Cython case: cpdef function
cpdef void cython_cpdef_env_ops():
    # Should fire: shallow copy in cpdef function
    cdef object env
    env = copy.copy(os.environ)  # PLW1507

# Cython case: cdef class method
cdef class EnvHandler:
    def copy_env_def(self):
        import copy, os
        env = copy.copy(os.environ)  # PLW1507
    
    cpdef void copy_env_cpdef(self):
        import copy, os
        env = copy.copy(os.environ)  # PLW1507
