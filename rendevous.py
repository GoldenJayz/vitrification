import socket

serversocket = socket.socket(socket.AF_INET, socket.SOCK_DGRAM) # could be DGRAM for UDP

serversocket.bind(("127.0.0.1", 80)) # socket.gethostname()


print("connected!")

waiting = True

while waiting:
    data, addr = serversocket.recvfrom(1024)
    print("Waiting on UDP packet...")
    
    if data != None:
        waiting = False
        
    print(data)
    print(addr)

    serversocket.sendto(f"{addr[1]}".encode("UTF-8"), addr)




# put a while true and loop to see when you get a connection packet.
