# PLW2101: useless-with-lock

import threading

counter = 0

# Should fire: lock created directly in with statement
def increment_bad():
    global counter
    with threading.Lock():  # PLW2101
        counter += 1

# Should fire: RLock created directly in with statement
def increment_rlock():
    global counter
    with threading.RLock():  # PLW2101
        counter += 1

# Valid: lock assigned to variable
lock = threading.Lock()

def increment_good():
    global counter
    with lock:
        counter += 1

# Cython case: def function
def cython_increment_bad():
    # Should fire: lock created directly in with statement in function
    global counter
    with threading.Lock():  # PLW2101
        counter += 1

# Cython case: cdef function
cdef void cython_cdef_increment_bad():
    # Should fire: lock created directly in with statement in cdef function
    with threading.Lock():  # PLW2101
        pass

# Cython case: cpdef function
cpdef void cython_cpdef_increment_bad():
    # Should fire: lock created directly in with statement in cpdef function
    with threading.RLock():  # PLW2101
        pass

# Cython case: cdef class method
cdef class LockHandler:
    def use_lock_def(self):
        with threading.Lock():  # PLW2101
            pass
    
    cpdef void use_lock_cpdef(self):
        with threading.RLock():  # PLW2101
            pass
