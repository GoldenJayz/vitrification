import socket

serversocket = socket.socket(socket.AF_INET, socket.SOCK_STREAM) # could be DGRAM for UDP

serversocket.bind((socket.gethostname(), 80))

serversocket.listen(2)

while True:
    (clientSocket, addr) = serversocket.accept()
    print(clientSocket)
    print(addr)

