# Messages of the errors of the system (reading a file) and of the internal errors, for the
# user. The file is given by the message around them.

system-not-found = fichier introuvable
system-permission-denied = accès refusé
system-is-a-directory = c'est un dossier, et non un fichier
system-already-exists = existe déjà : un autre programme l'a créé
system-invalid-data = le fichier n'est pas un texte UTF-8
system-other = erreur système : { $message }
service-export-own-file = ce fichier appartient à l'application : un export ne le remplace pas
internal-error = erreur interne : { $detail }

## A file and what went wrong with it (errors of the opening and of the sources)

system-file-line = { $file } : { $detail }
