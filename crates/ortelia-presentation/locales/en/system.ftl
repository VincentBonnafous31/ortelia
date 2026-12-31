# Messages of the errors of the system (reading a file) and of the internal errors, for the
# user. The file is given by the message around them.

system-not-found = file not found
system-permission-denied = permission denied
system-is-a-directory = is a directory, not a file
system-already-exists = already exists: it was created by another program
system-invalid-data = the file is not UTF-8 text
system-other = system error: { $message }
service-export-own-file = this file belongs to the application: an export does not replace it
internal-error = internal error: { $detail }

## A file and what went wrong with it (errors of the opening and of the sources)

system-file-line = { $file }: { $detail }
