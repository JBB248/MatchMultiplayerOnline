import {useEffect, useState} from "react";

interface HealthResponse
{
    status:string;
    message:string;
}

function App()
{
    const [serverStatus, setServerStatus] = useState("Connecting...");

    useEffect(() => {
        fetch("http://localhost:3000/health")
            .then((response) => {
                if(!response.ok)
                    throw new Error("Server returned an error");

                return response.json();
            })
            .then((data:HealthResponse) => {
                setServerStatus(data.message);
            })
            .catch(() => {
                setServerStatus("Could not connect to server");
            });
    }, []);

    return(
        <main style={{padding: "2rem"}}>
            <h1>Multiplayer Game</h1>
            <h2>Backend Connection</h2>
            <p>{serverStatus}</p>
        </main>
    );
}

export default App;
