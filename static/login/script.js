const loginInput = document.querySelector(".login");
const passwordInput = document.querySelector(".password");
const button = document.querySelector(".auth");

button.addEventListener("click", async () => {
    const name = loginInput.value;
    const password = passwordInput.value;

    if (!name || !password) {
        alert("Заполни все поля");
        return;
    }

    try {
        const response = await fetch("/login", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({
                name: name,
                password: password
            })
        });

        const data = await response.json();
        console.log(data);

        if (!response.ok) {
            alert(data.error || "Ошибка входа");
            return;
        }

        window.location.href = "/my_user";

    } catch (error) {
        console.error(error);
        alert("Ошибка соединения с сервером");
    }
});

const signupButton = document.querySelector(".signup-button");

signupButton.addEventListener("click", () => {
    window.location.href = "/sign_up";
});