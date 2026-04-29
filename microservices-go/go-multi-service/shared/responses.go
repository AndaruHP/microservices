package shared

type ErrorResponse struct {
	Error string `json:"error"`
}

func NewAPIResponse(data interface{}, errMsg string) APIResponse {
	if errMsg != "" {
		return APIResponse{Success: false, Error: errMsg}
	}
	return APIResponse{Success: true, Data: data}
}
