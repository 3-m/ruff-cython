# ssh-no-host-key-verification in various contexts

import paramiko

# Python baseline
def py_fn():
    ssh = paramiko.SSHClient()
    ssh.set_missing_host_key_policy(paramiko.AutoAddPolicy)  # S507

# cdef function
cdef void c_fn():
    ssh = paramiko.SSHClient()
    ssh.set_missing_host_key_policy(paramiko.AutoAddPolicy)  # S507

# cpdef function
cpdef void cp_fn():
    ssh = paramiko.SSHClient()
    ssh.set_missing_host_key_policy(paramiko.AutoAddPolicy)  # S507

# cdef class with method
cdef class MyClass:
    def method(self):
        ssh = paramiko.SSHClient()
        ssh.set_missing_host_key_policy(paramiko.AutoAddPolicy)  # S507

# Negative
def ok_fn():
    ssh = paramiko.SSHClient()
    ssh.set_missing_host_key_policy(paramiko.RejectPolicy)
